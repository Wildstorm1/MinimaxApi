/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use lambda_runtime::{ Error, LambdaEvent };
use std::future::Future;

/// Interface over a handler that processes requests
pub trait Route {
    /// Handles the lambda request
    /// 
    /// @param event - the lambda event to handle
    fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> impl Future<Output = Result<ApiGatewayProxyResponse, Error>> + Send;
}