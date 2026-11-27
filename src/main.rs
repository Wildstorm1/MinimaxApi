/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

pub mod database;
pub mod handler;
pub mod game;

use lambda_runtime::{ run, service_fn, Error };
use handler::function_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(function_handler)).await
}
