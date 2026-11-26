/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use lambda_runtime::{ Error, LambdaEvent };
use super::disconnect::disconnect_handler;
use super::connect::connect_handler;
use super::default::default_handler;
use super::create::create_handler;
use super::join::join_handler;
use super::turn::turn_handler;

/// Routes incomming lambda request to the proper event handler for
/// its websocket route
/// 
/// @param event - the lambda event received from api gateway\
/// @return an immediate response to api-gateway
pub async fn function_handler(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let ctx = event.payload.request_context.clone();
    let route_key = ctx.route_key.as_deref().unwrap_or("$default");
    let connection_id = ctx.connection_id.unwrap_or_default();

    println!("Client route_key: {}", route_key);

    match route_key {
        "$connect" => {
            println!("Client connected: {}", connection_id);
            return connect_handler(event);
        },
        "$disconnect" => {
            println!("Client disconnected: {}", connection_id);
            return disconnect_handler(event);
        },
        "join" => {
            println!("Client joined: {}", connection_id);
            return join_handler(event);
        },
        "create" => {
            println!("Client created: {}", connection_id);
            return create_handler(event);
        },
        "turn" => {
            println!("Client took turn: {}", connection_id);
            return turn_handler(event);
        },
        _ => {
            println!("Unmapped endpoint, ignoring: {}", connection_id);
            return default_handler(event);
        },
    }
}