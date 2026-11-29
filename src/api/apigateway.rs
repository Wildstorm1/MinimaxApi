/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_sdk_apigatewaymanagement::{ Client };
use aws_sdk_apigatewaymanagement::primitives::Blob;
use lambda_runtime::tracing::{ error };
use super::apitrait::{ Api, SendRoomRequest, SendRoomResponse };

pub struct ApiGatewayApi {
    client: Client,
}

impl ApiGatewayApi {
    pub fn new(
        client: Client,
    ) -> Self {
        Self {
            client: client,
        }
    }
}

impl Api for ApiGatewayApi {
    async fn send_room(&self, request: SendRoomRequest) -> SendRoomResponse {
        let room_as_json = match serde_json::to_string(&request.room) {
            Ok(json) => json,
            Err(err) => {
                error!("Error serializing room to json: {}", err);

                return SendRoomResponse {
                    success: false,
                };
            }
        };

        let post_response = self.client.post_to_connection()
            .connection_id(request.connection_id)
            .data(Blob::new(room_as_json.as_bytes()))
            .send()
            .await;

        match post_response {
            Ok(_output) => {
                SendRoomResponse {
                    success: true,
                }
            },
            Err(err) => {
                error!("Error posting to api connection: {}", err);

                SendRoomResponse {
                    success: false,
                }
            }
        }
    }
}