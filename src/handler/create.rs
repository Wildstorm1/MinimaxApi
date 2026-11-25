/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::encodings::{ Body };
use aws_lambda_events::http::HeaderMap;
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

/// Processes request to create websocket
/// 
/// @param event - the lambda event received from api gateway
/// @return an immediate response to api-gateway
pub fn create_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    let request: CreateGameRequest = match serde_json::from_str(&body) {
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

    if request.game_type != "hexagon" || request.game_type != "square" {
        return Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(422)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": false, "error": "invalid game type" }}"#).to_owned()
                ))
                .is_base64_encoded(false)
                .build()
        );
    }

    if request.size != "small" || request.size != "medium" || request.size != "large" {
        return Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(422)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": false, "error": "invalid game size" }}"#).to_owned()
                ))
                .is_base64_encoded(false)
                .build()
        );
    }

    if request.opponent != "human" || request.opponent != "ai" {
        return Ok(
            ApiGatewayProxyResponse::builder()
                .status_code(422)
                .headers(HeaderMap::new())
                .multi_value_headers(HeaderMap::new())
                .body(Body::Text(
                    format!(r#"{{ "success": false, "error": "invalid game opponent" }}"#).to_owned()
                ))
                .is_base64_encoded(false)
                .build()
        );
    }

    let room_id = Alphanumeric.sample_string(&mut rand::rng(), 8);

    Ok(
        ApiGatewayProxyResponse::builder()
            .status_code(200)
            .headers(HeaderMap::new())
            .multi_value_headers(HeaderMap::new())
            .body(Body::Text(
                format!(r#"{{ "success": true, "room": "{}" }}"#, room_id).to_owned()
            ))
            .is_base64_encoded(false)
            .build()
    )
}

#[cfg(test)]
mod tests {
    use super::super::testing::create_mock_request;
    use super::*;

    #[test]
    fn create_handler_invalid_json() {
        let event = create_mock_request(
            "create".to_owned(),
            format!(r#"{{ "action": "create" }}"#).to_owned()
        );

        let response = create_handler(event);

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