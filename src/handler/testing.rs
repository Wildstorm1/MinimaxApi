/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{
    ApiGatewayWebsocketProxyRequest,
    ApiGatewayWebsocketProxyRequestContext,
    ApiGatewayRequestIdentity,
    ApiGatewayRequestAuthorizer
};
use aws_lambda_events::http::HeaderMap;
use aws_lambda_events::query_map::QueryMap;
use lambda_runtime::{ Context, LambdaEvent };
use std::collections::HashMap;

/// Creates a basic lambda request to use to test endpoint handlers
/// 
/// @param route_key - websocket route to put into the request\
/// @param body - the json body string to put into the request
pub fn create_mock_request(
    route_key: String,
    body: String
) -> LambdaEvent<ApiGatewayWebsocketProxyRequest> {
    let request_context = ApiGatewayWebsocketProxyRequestContext::builder()
        .route_key(route_key)
        .identity(ApiGatewayRequestIdentity::builder().build())
        .authorizer(
            ApiGatewayRequestAuthorizer::builder()
                .fields(HashMap::new())
                .build()
        )
        .connected_at(0)
        .request_time_epoch(0)
        .build();

    let request = ApiGatewayWebsocketProxyRequest::builder()
        .request_context(request_context)
        .headers(HeaderMap::new())
        .multi_value_headers(HeaderMap::new())
        .body(body)
        .is_base64_encoded(false)
        .query_string_parameters(QueryMap::default())
        .multi_value_query_string_parameters(QueryMap::default())
        .path_parameters(HashMap::new())
        .stage_variables(HashMap::new())
        .build();

    LambdaEvent::new(request, Context::default())
}