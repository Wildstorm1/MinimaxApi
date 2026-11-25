/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::http::HeaderMap;
use lambda_runtime::{ Error, LambdaEvent };

/// Processes request to default websocket
/// 
/// @param event - the lambda event received from api gateway
/// @return an immediate response to api-gateway
pub fn default_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    /* We don't parse into a request struct because default structure is unknown */
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    Ok(
        ApiGatewayProxyResponse::builder()
            .status_code(200)
            .headers(HeaderMap::new())
            .multi_value_headers(HeaderMap::new())
            .is_base64_encoded(false)
            .build()
    )
}