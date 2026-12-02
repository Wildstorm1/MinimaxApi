/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::encodings::{ Body };
use aws_lambda_events::http::HeaderMap;
use lambda_runtime::{ Error, LambdaEvent };
use lambda_runtime::tracing::{ error, info };
use rand::distr::{ Alphanumeric, SampleString };
use std::collections::HashMap;
use std::sync::LazyLock;
use serde::Deserialize;
use uuid::Uuid;
use super::super::game::cell::PLAYER_SHIFT;
use super::super::database::dbtrait::{ Database, StoreRequest, Record };
use super::super::game::state::{ GameState, Player, Room };
use super::super::game::board::{ GameType, Opponent, Size, Board };
use super::route::Route;

pub struct CreateRoute<'a, D: Database + Sync> {
    database: &'a D,
}

impl <'a, D: Database + Sync> CreateRoute<'a, D> {
    /// Creates a new create route
    /// 
    /// @param database - the database to store and load matches from
    pub fn new(database: &'a D) -> Self {
        Self {
            database: database
        }
    }
}

#[derive(Debug, Deserialize)]
struct CreateGameRequest {
    action: String,
    request_id: String,
    game_type: String,
    opponent: String,
    size: String,
}

static VALID_SIZE_MAP: LazyLock<HashMap<&'static str, Size>> = LazyLock::new(|| {
    HashMap::from([
        ("small", Size::Small),
        ("medium", Size::Medium),
        ("large", Size::Large),
    ])
});

static VALID_OPPONENT_MAP: LazyLock<HashMap<&'static str, Opponent>> = LazyLock::new(|| {
    HashMap::from([
        ("human", Opponent::Human),
        ("ai", Opponent::AI),
    ])
});

static VALID_TYPE_MAP: LazyLock<HashMap<&'static str, GameType>> = LazyLock::new(|| {
    HashMap::from([
        ("hexagon", GameType::Hexagon),
        ("square", GameType::Square),
    ])
});

impl <'a, D: Database + Sync> Route for CreateRoute<'a, D> {
    /// Processes request to create websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let body = event.payload.body.unwrap_or("{}".to_owned());

        let request: CreateGameRequest = match serde_json::from_str(&body) {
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

        let normalized_opponent = request.opponent.to_ascii_lowercase();
        let normalized_game_type = request.game_type.to_ascii_lowercase();
        let normalized_size = request.size.to_ascii_lowercase();

        let opponent = VALID_OPPONENT_MAP.get(normalized_opponent.as_str());
        let game_type = VALID_TYPE_MAP.get(normalized_game_type.as_str());
        let size = VALID_SIZE_MAP.get(normalized_size.as_str());

        if game_type.is_none() {
            error!("No game type found for input: {:?}", request);

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(422)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "invalid game type", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if size.is_none() {
            error!("No size found for input: {:?}", request);

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(422)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "invalid game size", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        if opponent.is_none() {
            error!("No opponent found for input: {:?}", request);

            return Ok(
                ApiGatewayProxyResponse::builder()
                    .status_code(422)
                    .headers(HeaderMap::new())
                    .multi_value_headers(HeaderMap::new())
                    .body(Body::Text(
                        format!(r#"{{ "success": false, "error": "invalid game opponent", "request_id": "{}" }}"#, request.request_id).to_owned()
                    ))
                    .is_base64_encoded(false)
                    .build()
            );
        }

        let mut board = Board::builder()
            .game_type(*game_type.unwrap())
            .opponent(*opponent.unwrap())
            .size(*size.unwrap())
            .build();

        let room_id = Alphanumeric.sample_string(&mut rand::rng(), 4);

        let mut connection_list = vec![];
        let mut start_player_index = 0;

        if *opponent.unwrap() == Opponent::AI {
            connection_list.push(Player {
                is_ai: true,
                avatar: "🤖".to_owned(),
                player_id: Uuid::new_v4().to_string(),
                connection_id: None,
            });

            let mut start_cell = board.get_cell_by_index(0);
            start_cell = start_cell | (1 << PLAYER_SHIFT) as u8;
            board.set_cell_by_index(0, start_cell);
            start_player_index = 1;
        }

        let store_request = StoreRequest {
            room_id: room_id.clone(),
            record: Record {
                room: Room {
                    state: GameState {
                        player_turn: start_player_index,
                        winner_id: 0,
                        board: board,
                    },
                    connections: connection_list,
                }
            },
            checksum: None,
        };

        info!("Storing game record into database");

        let store_response = self.database.store(store_request).await;

        if !store_response.success {
            error!("Error saving record to database");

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

        info!("Returning created room_id to user");

        Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(200)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": true, "room": "{}", "request_id": "{}" }}"#, room_id, request.request_id).to_owned()
                ))
                .is_base64_encoded(false)
                .build()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::database::mock::MockDatabase;
    use super::super::testing::create_mock_request;
    use super::*;

    #[tokio::test]
    async fn create_handler_invalid_json() {
        let event = create_mock_request(
            "create".to_owned(),
            format!(r#"{{ "action": "create", "request_id": "uuid" }}"#).to_owned()
        );

        let mock_database = MockDatabase::new();
        let route = CreateRoute::new(&mock_database);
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

    #[tokio::test]
    async fn create_handler_invalid_game_type() {
        let event = create_mock_request(
            "create".to_owned(),
            format!(r#"{{ "action": "create", "game_type": "triangle", "opponent": "ai", "size": "small", "request_id": "uuid" }}"#).to_owned()
        );

        let mock_database = MockDatabase::new();
        let route = CreateRoute::new(&mock_database);
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 422);
        assert!(response.body.is_some());

        match response.body.unwrap() {
            Body::Text(text) => {
                assert!(text.contains(r#""error":"#));
                assert!(text.contains(r#""success": false"#));
            },
            _ => assert!(false)
        }
    }

    #[tokio::test]
    async fn create_handler_invalid_opponent() {
        let event = create_mock_request(
            "create".to_owned(),
            format!(r#"{{ "action": "create", "game_type": "square", "opponent": "nono", "size": "small", "request_id": "uuid" }}"#).to_owned()
        );

        let mock_database = MockDatabase::new();
        let route = CreateRoute::new(&mock_database);
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 422);
        assert!(response.body.is_some());

        match response.body.unwrap() {
            Body::Text(text) => {
                assert!(text.contains(r#""error":"#));
                assert!(text.contains(r#""success": false"#));
            },
            _ => assert!(false)
        }
    }

    #[tokio::test]
    async fn create_handler_invalid_size() {
        let event = create_mock_request(
            "create".to_owned(),
            format!(r#"{{ "action": "create", "game_type": "square", "opponent": "ai", "size": "tiny", "request_id": "uuid" }}"#).to_owned()
        );

        let mock_database = MockDatabase::new();
        let route = CreateRoute::new(&mock_database);
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 422);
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