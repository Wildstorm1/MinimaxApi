/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

pub mod database;
pub mod handler;
pub mod game;

use lambda_runtime::{ run, service_fn, Error };
use handler::{ Route, EndpointRouter };

#[tokio::main]
async fn main() -> Result<(), Error> {
    let config = aws_config::load_from_env().await;
    let client = aws_sdk_dynamodb::Client::new(&config);
    let table_name = std::env::var("ROOM_DYNAMODB_TABLE_NAME").unwrap();

    let database = database::dynamodb::DynamoDbDatabase::new(client, table_name);
    let endpoint_handler = std::sync::Arc::new(EndpointRouter::new(database));

    run(service_fn(|event| {
        let handler = std::sync::Arc::clone(&endpoint_handler);

        async move {
            handler.handle_request(event).await
        }
    })).await
}
