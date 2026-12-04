/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use std::time::Instant;
use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use aws_lambda_events::encodings::{ Body };
use lambda_runtime::tracing::{ error, info };
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;
use super::super::game::cell::{ COLOR_BITS };
use super::super::game::state::{ Room };
use super::super::game::algorithm::{ apply_color_to_current_player };
use super::super::game::ai::{ transposition_ai_select_color, FillerTerminalEvaluator, FillerScoreGenerator, FillerMoveGenerator };
use super::super::api::apitrait::{ Api, SendRoomRequest };
use super::super::database::dbtrait::{ Database, GetRequest, StoreRequest, Record };
use super::route::Route;

pub struct TurnRoute<'a, D: Database + Sync, A: Api + Sync> {
    database: &'a D,
    api: &'a A,
}

impl <'a, D: Database + Sync, A: Api + Sync> TurnRoute<'a, D, A> {
    /// Creates a new turn route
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
struct TurnGameRequest {
    action: String,
    request_id: String,
    room: String,
    player_id: String,
    color: u8,
}

impl <'a, D: Database + Sync, A: Api + Sync> Route for TurnRoute<'a, D, A> {
    /// Processes request to turn websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let body = event.payload.body.unwrap_or("{}".to_owned());

        let request: TurnGameRequest = match serde_json::from_str(&body) {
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

        let game_record = get_response.record.unwrap();
        let connections = game_record.room.connections;
        let mut state = game_record.room.state;

        let player_index = connections.iter().position(|player| {
            player.player_id == request.player_id
        });

        if state.winner_id != 0 {
            error!("Game is already over, cannot continue playing");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "game is over", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if connections.len() < 2 {
            error!("Not enough players have joined to play the game");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "not enough players", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if player_index.is_none() || player_index.unwrap() as u8 != state.player_turn {
            error!("Player invalid or it is not currently player ids turn");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "not players turn", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if connections[player_index.unwrap()].is_ai {
            error!("Given player is ai and is invalid to take a turn for");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "not players turn", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if request.color >= state.board.get_colors() {
            error!("Given color is out of range of valid colors");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "invalid color", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if
            request.color == state.board.get_cell_by_index(0) & COLOR_BITS ||
            request.color == state.board.get_cell_by_index(state.board.len() - 1) & COLOR_BITS
        {
            error!("Given color is currently not selectable");

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(400)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "invalid color", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        apply_color_to_current_player(&mut state, request.color);

        let store_request = StoreRequest {
            room_id: request.room.clone(),
            record: Record {
                room: Room {
                    state: state.clone(),
                    connections: connections.clone(),
                }
            },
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

        for player in &connections {
            if player.connection_id.is_some() {
                let send_room_result = self.api.send_room(SendRoomRequest {
                    connection_id: player.connection_id.to_owned().unwrap(),
                    room: Room {
                        state: state.clone(),
                        connections: connections.clone(),
                    }
                }).await;

                if !send_room_result.success {
                    error!("Error sending room to player connection, continuing anyways");
                }
            }
        };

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

        let game_record = get_response.record.unwrap();
        let connections = game_record.room.connections;
        let mut state = game_record.room.state;
        let player = connections.get(state.player_turn as usize);

        if player.is_some() && player.unwrap().is_ai && state.winner_id == 0 {
            let max_depth = std::env::var("MAX_DEPTH").unwrap().parse().unwrap();
            let start_time = Instant::now();
            let next_color = transposition_ai_select_color::<
                _,
                _,
                FillerTerminalEvaluator,
                FillerScoreGenerator,
                FillerMoveGenerator
            >(state.clone(), max_depth);
            let duration = start_time.elapsed();
            let end_time = Instant::now();
            info!("CacheAlphaBeta2 Nanos Timing {}: {} - {:?} {:?}", max_depth, duration.as_nanos(), start_time, end_time);

            apply_color_to_current_player(&mut state, next_color);

            let store_request = StoreRequest {
                room_id: request.room.clone(),
                record: Record {
                    room: Room {
                        state: state.clone(),
                        connections: connections.clone(),
                    }
                },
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

            for player in &connections {
                if player.connection_id.is_some() {
                    let send_room_result = self.api.send_room(SendRoomRequest {
                        connection_id: player.connection_id.to_owned().unwrap(),
                        room: Room {
                            state: state.clone(),
                            connections: connections.clone(),
                        }
                    }).await;

                    if !send_room_result.success {
                        error!("Error sending room to player connection, continuing anyways");
                    }
                }
            };
        }

        Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(200)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": true, "request_id": "{}" }}"#, request.request_id).to_owned()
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
    async fn turn_handler_invalid_json() {
        let event = create_mock_request(
            "turn".to_owned(),
            format!(r#"{{ "action": "turn" }}"#).to_owned()
        );

        let mock_api = MockApi::new();
        let mock_database = MockDatabase::new();
        let route = TurnRoute::new(&mock_database, &mock_api);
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