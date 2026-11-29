/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use lambda_runtime::tracing::{ error, info };
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;
use super::route::Route;

pub struct DisconnectRoute {}

impl DisconnectRoute {
    /// Creates a new disconnect route
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Deserialize)]
struct DisconnectRequest {}

impl Route for DisconnectRoute {
    /// Processes request to disconnect websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let body = event.payload.body.unwrap_or("{}".to_owned());

        let request: DisconnectRequest = match serde_json::from_str(&body) {
            Ok(request) => request,
            Err(err) => {
                error!("Json error: {:?}", err);

                return Ok(
                    ApiGatewayProxyResponse::builder()
                        .status_code(400)
                        .headers(HeaderMap::new())
                        .multi_value_headers(HeaderMap::new())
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
                .is_base64_encoded(false)
                .build()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::create_mock_request;
    use super::*;

    #[tokio::test]
    async fn disconnect_handler_invalid_json() {
        let event = create_mock_request(
            "$disconnect".to_owned(),
            format!(r#"{{ "action": "$disconnect", }}"#).to_owned()
        );

        let route = DisconnectRoute::new();
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 400);
        assert!(response.body.is_none());
    }

    #[tokio::test]
    async fn disconnect_handler_returns_success() {
        let event = create_mock_request(
            "$disconnect".to_owned(),
            format!(r#"{{ }}"#).to_owned()
        );

        let route = DisconnectRoute::new();
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 200);
        assert!(response.body.is_none());
    }
}