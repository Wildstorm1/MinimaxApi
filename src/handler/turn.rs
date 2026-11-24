/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::encodings::{ Body };
use aws_sdk_apigatewaymanagement::{ Client as ApiGwClient };
use aws_sdk_apigatewaymanagement::config::{ Builder as ApiGwConfigBuilder, Region };
use aws_sdk_apigatewaymanagement::primitives::Blob;
use lambda_runtime::{ Error, LambdaEvent };
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct TurnGameRequest {
    action: String,
    room: String,
    player_id: String,
    color: u8,
}

/*
 * Processes request to turn websocket
 * @param event - the lambda event received from api gateway
 * @return an immediate response to api-gateway
 */
pub fn turn_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    let request: TurnGameRequest = match serde_json::from_str(&body) {
        Ok(request) => request,
        Err(err) => {
            println!("Json error: {:?}", err);

            return Ok(ApiGatewayProxyResponse {
                status_code: 400,
                body: Some(Body::Text(
                    format!("{{ success: false, error: 'could not parse json request' }}").to_owned()
                )),
                ..Default::default()
            });
        }
    };

    println!("Parsed request: {:?}", request);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        body: Some(Body::Text(
            format!("{{ success: true }}").to_owned()
        )),
        ..Default::default()
    })
}