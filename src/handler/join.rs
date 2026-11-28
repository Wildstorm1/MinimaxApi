/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use aws_lambda_events::encodings::{ Body };
use aws_sdk_apigatewaymanagement::{ Client as ApiGwClient };
use aws_sdk_apigatewaymanagement::config::{ Builder as ApiGwConfigBuilder, Region };
use aws_sdk_apigatewaymanagement::primitives::Blob;
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;
use uuid::Uuid;
use super::super::database::dbtrait::{ Database, GetRequest, StoreRequest };
use super::route::Route;

pub struct JoinRoute<'a, D: Database + Sync> {
    database: &'a D,
}

impl <'a, D: Database + Sync> JoinRoute<'a, D> {
    /// Creates a new join route
    /// 
    /// @param database - the database to store and load matches from
    pub fn new(database: &'a D) -> Self {
        Self {
            database: database
        }
    }
}

#[derive(Debug, Deserialize)]
struct JoinGameRequest {
    action: String,
    room: String,
}

impl <'a, D: Database + Sync> Route for JoinRoute<'a, D> {
    /// Processes request to join websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let body = event.payload.body.unwrap_or("{}".to_owned());

        let request: JoinGameRequest = match serde_json::from_str(&body) {
            Ok(request) => request,
            Err(err) => {
                println!("Json error: {:?}", err);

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

        println!("Parsed request: {:?}", request);

        let player_id = Uuid::new_v4();

        Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(200)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": true, "player_id": "{}" }}"#, player_id).to_owned()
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
    async fn join_handler_invalid_json() {
        let event = create_mock_request(
            "join".to_owned(),
            format!(r#"{{ "action": "join" }}"#).to_owned()
        );

        let mock_database = MockDatabase::new();
        let route = JoinRoute::new(&mock_database);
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

/*
if let (Some(domain), Some(stage)) = (ctx.domain_name, ctx.stage) {
    let endpoint_url = format!("https://{}/{}", domain, stage);
    send_message(&endpoint_url, &connection_id, "Message received!").await?;
}

async fn send_message(endpoint_url: &str, connection_id: &str, msg: &str) -> Result<(), Error> {
    let shared_config = aws_config::load_from_env().await;
    let api_config = ApiGwConfigBuilder::from(&shared_config)
        .endpoint_url(endpoint_url)
        .region(Region::new("us-east-1"))
        .build();

    let client = ApiGwClient::from_conf(api_config);

    client
        .post_to_connection()
        .connection_id(connection_id)
        .data(Blob::new(msg.as_bytes()))
        .send()
        .await?;

    Ok(())
}
*/