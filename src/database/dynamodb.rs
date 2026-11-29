/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_sdk_dynamodb::{ Client };
use aws_sdk_dynamodb::types::{ AttributeValue };
use aws_sdk_dynamodb::primitives::Blob;
use lambda_runtime::tracing::{ error };
use std::time::{ SystemTime, UNIX_EPOCH };
use postcard::{ to_stdvec, from_bytes };
use sha2::{ Sha256, Digest };
use super::dbtrait::{ Database, StoreRequest, StoreResponse, GetRequest, GetResponse };

/// Seconds to add to the current time before the dynamodb record will expire
const TTL_SECONDS: u64 = 86400;

pub struct DynamoDbDatabase {
    client: Client,
    table_name: String,
}

impl DynamoDbDatabase {
    pub fn new(
        client: Client,
        table_name: String,
    ) -> Self {
        Self {
            client: client,
            table_name: table_name,
        }
    }
}

impl Database for DynamoDbDatabase {
    async fn store(&self, request: StoreRequest) -> StoreResponse {
        let seconds_timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(duration) => duration.as_secs(),
            Err(err) => {
                error!("Error getting unix timestamp: {}", err);

                return StoreResponse {
                    success: false,
                };
            },
        };

        let expiration_date = format!("{}", seconds_timestamp + TTL_SECONDS);

        let record_bytes = match to_stdvec(&request.record) {
            Ok(bytes) => bytes,
            Err(err) => {
                error!("Error serializing record to bytes: {}", err);

                return StoreResponse {
                    success: false,
                };
            }
        };

        let checksum = Sha256::digest(record_bytes.clone()).to_vec();

        let mut put_item_builder = self.client.put_item()
            .table_name(self.table_name.clone())
            .item("expires_at", AttributeValue::N(expiration_date))
            .item("checksum", AttributeValue::B(Blob::new(checksum)))
            .item("room_id", AttributeValue::S(request.room_id))
            .item("state", AttributeValue::B(Blob::new(record_bytes)));

        if request.checksum.is_some() {
            put_item_builder = put_item_builder.condition_expression("#cs = :expected")
                .expression_attribute_names("#cs", "checksum")
                .expression_attribute_values(
                    ":expected",
                    AttributeValue::B(Blob::new(request.checksum.unwrap()))
                );
        }

        let db_result = put_item_builder.send().await;

        match db_result {
            Ok(_output) => {
                StoreResponse {
                    success: true,
                }
            },
            Err(err) => {
                error!("Error storing type to dynamodb: {}", err);

                StoreResponse {
                    success: false,
                }
            }
        }
    }

    async fn get(&self, request: GetRequest) -> GetResponse {
        let db_result = self.client.get_item()
            .table_name(self.table_name.clone())
            .key("room_id", AttributeValue::S(request.room_id))
            .send()
            .await;

        let response = match db_result {
            Ok(output) => output,
            Err(err) => {
                error!("Error getting record from dynamodb: {}", err);

                return GetResponse {
                    success: false,
                    record: None,
                    checksum: None,
                };
            }
        };

        let item = match response.item() {
            Some(item) => item,
            None => {
                error!("Error finding item in database response");

                return GetResponse {
                    success: false,
                    record: None,
                    checksum: None,
                };
            }
        };

        if !item.contains_key("state") || !item.contains_key("checksum") {
            error!("Error expected key not found in database response");

            return GetResponse {
                success: false,
                record: None,
                checksum: None,
            };
        }

        let game_state_binary = match item.get("state").unwrap() {
            AttributeValue::B(blob) => blob.clone().into_inner(),
            _ => {
                error!("Error state is not of expected type blob");

                return GetResponse {
                    success: false,
                    record: None,
                    checksum: None,
                };
            }
        };

        let checksum_binary = match item.get("checksum").unwrap() {
            AttributeValue::B(blob) => blob.clone().into_inner(),
            _ => {
                error!("Error checksum is not of expected type blob");

                return GetResponse {
                    success: false,
                    record: None,
                    checksum: None,
                };
            }
        };

        match from_bytes(&game_state_binary) {
            Ok(record) => {
                GetResponse {
                    success: true,
                    record: Some(record),
                    checksum: Some(checksum_binary),
                }
            },
            Err(err) => {
                error!("Error deserializing record from binary: {}", err);

                GetResponse {
                    success: false,
                    record: None,
                    checksum: None,
                }
            }
        }
    }
}