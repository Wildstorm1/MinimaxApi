/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct ConnectRequest {
    action: String,
}

/*
 * Processes request to connect websocket
 * @param event - the lambda event received from api gateway
 * @return an immediate response to api-gateway
 */
pub fn connect_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());
    let request: ConnectRequest = serde_json::from_str(&body)?;

    println!("Parsed request: {:?}", request);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        ..Default::default()
    })
}