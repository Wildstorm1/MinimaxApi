/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_sdk_dynamodb::{ Client };
use aws_sdk_dynamodb::types::{ AttributeValue };
use aws_sdk_dynamodb::primitives::Blob;
use std::time::{ SystemTime, UNIX_EPOCH };
use postcard::{ to_stdvec, from_bytes };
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
                println!("Error getting unix timestamp: {}", err);

                return StoreResponse {
                    success: false,
                };
            },
        };

        let expiration_date = format!("{}", seconds_timestamp + TTL_SECONDS);

        let record_bytes = match to_stdvec(&request.record) {
            Ok(bytes) => Blob::new(bytes),
            Err(err) => {
                println!("Error serializing record to bytes: {}", err);

                return StoreResponse {
                    success: false,
                };
            }
        };

        let db_result = self.client.put_item()
            .table_name(self.table_name.clone())
            .item("expires_at", AttributeValue::N(expiration_date))
            .item("room_id", AttributeValue::S(request.room_id))
            .item("state", AttributeValue::B(record_bytes))
            .send()
            .await;

        match db_result {
            Ok(_output) => {
                StoreResponse {
                    success: true,
                }
            },
            Err(err) => {
                println!("Error storing type to dynamodb: {}", err);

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
                println!("Error getting record from dynamodb: {}", err);

                return GetResponse {
                    success: false,
                    record: None,
                };
            }
        };

        let item = match response.item() {
            Some(item) => item,
            None => {
                return GetResponse {
                    success: true,
                    record: None,
                };
            }
        };

        if !item.contains_key("state") {
            return GetResponse {
                success: true,
                record: None,
            };
        }

        let game_state_binary = match item.get("state").unwrap() {
            AttributeValue::B(blob) => blob.clone().into_inner(),
            _ => {
                return GetResponse {
                    success: true,
                    record: None,
                };
            }
        };

        match from_bytes(&game_state_binary) {
            Ok(record) => {
                GetResponse {
                    success: true,
                    record: Some(record),
                }
            },
            Err(err) => {
                println!("Error deserializing record from binary: {}", err);

                GetResponse {
                    success: false,
                    record: None,
                }
            }
        }
    }
}