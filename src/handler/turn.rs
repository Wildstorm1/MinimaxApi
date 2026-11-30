/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use aws_lambda_events::encodings::{ Body };
use lambda_runtime::tracing::{ error, info };
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;
use super::super::api::apitrait::{ Api, SendRoomRequest };
use super::super::database::dbtrait::{ Database };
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

        Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(200)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": true }}"#).to_owned()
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