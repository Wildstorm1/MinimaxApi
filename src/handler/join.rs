/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use aws_lambda_events::encodings::{ Body };
use lambda_runtime::tracing::{ error, info };
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;
use uuid::Uuid;
use super::super::game::cell::PLAYER_SHIFT;
use super::super::game::state::{ Player };
use super::super::api::apitrait::{ Api, SendRoomRequest };
use super::super::database::dbtrait::{ Database, GetRequest, StoreRequest };
use super::route::Route;

pub struct JoinRoute<'a, D: Database + Sync, A: Api + Sync> {
    database: &'a D,
    api: &'a A,
}

impl <'a, D: Database + Sync, A: Api + Sync> JoinRoute<'a, D, A> {
    /// Creates a new join route
    /// 
    /// @param database - the database to store and load matches from
    /// @param api - the api used to push updates back to users
    pub fn new(
        database: &'a D,
        api: &'a A,
    ) -> Self {
        Self {
            database: database,
            api: api,
        }
    }
}

#[derive(Debug, Deserialize)]
struct JoinGameRequest {
    action: String,
    request_id: String,
    room: String,
}

impl <'a, D: Database + Sync, A: Api + Sync> Route for JoinRoute<'a, D, A> {
    /// Processes request to join websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let ctx = event.payload.request_context.clone();
        let connection_id = ctx.connection_id.unwrap_or_default();
        let body = event.payload.body.unwrap_or("{}".to_owned());

        let request: JoinGameRequest = match serde_json::from_str(&body) {
            Ok(request) => request,
            Err(err) => {
                error!("Json error: {:?}", err);

                return Ok(
                    ApiGatewayProxyResponse::builder()
                        .status_code(400)
                        .headers(HeaderMap::new())
                        .multi_value_headers(HeaderMap::new())
                        .body(Body::Text(
                            format!(r#"{{ "success": false, "error": "could not parse json request" }}"#).to_owned()
                        ))
                        .is_base64_encoded(false)
                        .build()
                );
            }
        };

        info!("Parsed request: {:?}", request);

        let get_request = GetRequest {
            room_id: request.room.clone(),
        };

        let get_response = self.database.get(get_request).await;

        if !get_response.success || get_response.checksum.is_none() || get_response.record.is_none() {
            error!("Unexpected response from database");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(500)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "no record for room in database", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        let mut game_record = get_response.record.unwrap();

        let is_already_connected = game_record.room.connections.iter().any(|player| {
            player.connection_id.is_some() && *player.connection_id.as_ref().unwrap() == connection_id
        });

        if is_already_connected {
            error!("Connection id {} already exists in connection list", connection_id);

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "player is already connected", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        let player_id = Uuid::new_v4();

        game_record.room.connections.push(Player {
            is_ai: false,
            avatar: "😀".to_owned(),
            player_id: player_id.to_string(),
            connection_id: Some(connection_id),
        });

        let player_index = game_record.room.connections.len() - 1;
        let board_cells = game_record.room.state.board.len();

        if player_index == 0 {
            let mut start_cell = game_record.room.state.board.get_cell_by_index(0);
            start_cell = start_cell | ((player_index + 1) << PLAYER_SHIFT) as u8;
            game_record.room.state.board.set_cell_by_index(0, start_cell);
        } else if player_index == 1 {
            let mut start_cell = game_record.room.state.board.get_cell_by_index(board_cells - 1);
            start_cell = start_cell | ((player_index + 1) << PLAYER_SHIFT) as u8;
            game_record.room.state.board.set_cell_by_index(board_cells - 1, start_cell);
        }

        let store_request = StoreRequest {
            room_id: request.room,
            record: game_record.clone(),
            checksum: Some(get_response.checksum.unwrap()),
        };

        let store_response = self.database.store(store_request).await;

        if !store_response.success {
            error!("Error storing record to database");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(500)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "error saving to database", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        for player in &game_record.room.connections {
            if player.connection_id.is_some() {
                let send_room_result = self.api.send_room(SendRoomRequest {
                    connection_id: player.connection_id.to_owned().unwrap(),
                    room: game_record.room.clone(),
                }).await;

                if !send_room_result.success {
                    error!("Error sending room to player connection, continuing anyways");
                }
            }
        };

        Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(200)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": true, "player_id": "{}", "request_id": "{}" }}"#, player_id, request.request_id).to_owned()
                ))
                .is_base64_encoded(false)
                .build()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::api::mock::MockApi;
    use super::super::super::database::mock::MockDatabase;
    use super::super::testing::create_mock_request;
    use super::*;

    #[tokio::test]
    async fn join_handler_invalid_json() {
        let event = create_mock_request(
            "join".to_owned(),
            format!(r#"{{ "action": "join" }}"#).to_owned()
        );

        let mock_api = MockApi::new();
        let mock_database = MockDatabase::new();
        let route = JoinRoute::new(&mock_database, &mock_api);
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 400);
        assert!(response.body.is_some());

        match response.body.unwrap() {
            Body::Text(text) => {
                assert!(text.contains(r#""error":"#));
                assert!(text.contains(r#""success": false"#));
            },
            _ => assert!(false)
        }
    }
}