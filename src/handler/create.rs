/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::encodings::{ Body };
use lambda_runtime::{ Error, LambdaEvent };
use rand::distr::{ Alphanumeric, SampleString };
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct CreateGameRequest {
    action: String,
    game_type: String,
    opponent: String,
    size: String,
}

/*
 * Processes request to create websocket
 * @param event - the lambda event received from api gateway
 * @return an immediate response to api-gateway
 */
pub fn create_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    let request: CreateGameRequest = match serde_json::from_str(&body) {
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

    if request.game_type != "hexagon" || request.game_type != "square" {
        return Ok(ApiGatewayProxyResponse {
            status_code: 422,
            body: Some(Body::Text(
                format!("{{ success: false, error: 'invalid game type' }}").to_owned()
            )),
            ..Default::default()
        });
    }

    if request.size != "small" || request.size != "medium" || request.size != "large" {
        return Ok(ApiGatewayProxyResponse {
            status_code: 422,
            body: Some(Body::Text(
                format!("{{ success: false, error: 'invalid game size' }}").to_owned()
            )),
            ..Default::default()
        });
    }

    if request.opponent != "human" || request.opponent != "ai" {
        return Ok(ApiGatewayProxyResponse {
            status_code: 422,
            body: Some(Body::Text(
                format!("{{ success: false, error: 'invalid game opponent' }}").to_owned()
            )),
            ..Default::default()
        });
    }

    let room_id = Alphanumeric.sample_string(&mut rand::rng(), 8);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        body: Some(Body::Text(
            format!("{{ success: true, room: {} }}", room_id).to_owned()
        )),
        ..Default::default()
    })
}