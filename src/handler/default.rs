/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use lambda_runtime::tracing::{ info };
use lambda_runtime::{ Error, LambdaEvent };
use super::route::Route;

pub struct DefaultRoute {}

impl DefaultRoute {
    /// Creates a new default route
    pub fn new() -> Self {
        Self {}
    }
}

impl Route for DefaultRoute {
    /// Processes request to default websocket
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        /* We don't parse into a request struct because default structure is unknown */
        let body = event.payload.body.unwrap_or("{}".to_owned());

        info!("Supplied body: {}", body);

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
    async fn default_handler_returns_success() {
        let event = create_mock_request(
            "$default".to_owned(),
            format!(r#"{{ }}"#).to_owned()
        );

        let route = DefaultRoute::new();
        let response = route.handle_request(event).await;

        assert!(response.is_ok());

        let response = response.unwrap();

        assert_eq!(response.status_code, 200);
        assert!(response.body.is_none());
    }
}