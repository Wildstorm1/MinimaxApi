/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use aws_lambda_events::encodings::{ Body };
use aws_sdk_apigatewaymanagement::{ Client as ApiGwClient };
use aws_sdk_apigatewaymanagement::config::{ Builder as ApiGwConfigBuilder, Region };
use aws_sdk_apigatewaymanagement::primitives::Blob;
use lambda_runtime::{ Error, LambdaEvent };
use rand::distr::{ Alphanumeric, SampleString };
use uuid::Uuid;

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
            return connect(event);
        },
        "$disconnect" => {
            println!("Client disconnected: {}", connection_id);
            return disconnect(event);
        },
        "join" => {
            println!("Client joined: {}", connection_id);
            return join(event);
        },
        "create" => {
            println!("Client created: {}", connection_id);
            return create(event);
        },
        "turn" => {
            println!("Client took turn: {}", connection_id);
            return turn(event);
        },
        _ => {
            println!("Unmapped endpoint, ignoring: {}", connection_id);
            return default(event);
        },
    }
}

fn connect(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        ..Default::default()
    })
}

fn disconnect(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        ..Default::default()
    })
}

fn default(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        ..Default::default()
    })
}

fn join(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    let player_id = Uuid::new_v4();

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        body: Some(Body::Text(
            format!("{{ player_id: {} }}", player_id).to_owned()
        )),
        ..Default::default()
    })
}

fn create(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    let room_id = Alphanumeric.sample_string(&mut rand::rng(), 8);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        body: Some(Body::Text(
            format!("{{ room: {} }}", room_id).to_owned()
        )),
        ..Default::default()
    })
}

fn turn(
    event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
) -> Result<ApiGatewayProxyResponse, Error> {
    let body = event.payload.body.unwrap_or("{}".to_owned());

    println!("Supplied body: {}", body);

    Ok(ApiGatewayProxyResponse {
        status_code: 200,
        ..Default::default()
    })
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