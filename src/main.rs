/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

pub mod database;
pub mod api;
pub mod handler;
pub mod game;

use lambda_runtime::{ run, service_fn, tracing, Error };
use handler::{ Route, EndpointRouter };

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();

    let endpoint_url = std::env::var("WEBSOCKET_ENDPOINT").unwrap();
    let table_name = std::env::var("ROOM_DYNAMODB_TABLE_NAME").unwrap();

    let config = aws_config::load_from_env().await;
    let db_client = aws_sdk_dynamodb::Client::new(&config);

    let api_config = aws_sdk_apigatewaymanagement::config::Builder::from(&config)
        .endpoint_url(endpoint_url)
        .region(aws_sdk_apigatewaymanagement::config::Region::new("us-east-1"))
        .build();

    let api_client = aws_sdk_apigatewaymanagement::Client::from_conf(api_config);

    let database = database::dynamodb::DynamoDbDatabase::new(db_client, table_name);
    let api = api::apigateway::ApiGatewayApi::new(api_client);
    let endpoint_handler = std::sync::Arc::new(EndpointRouter::new(database, api));

    run(service_fn(|event| {
        let handler = std::sync::Arc::clone(&endpoint_handler);

        async move {
            handler.handle_request(event).await
        }
    })).await
}
