/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use aws_lambda_events::apigw::{ ApiGatewayProxyResponse, ApiGatewayWebsocketProxyRequest };
use lambda_runtime::tracing::{ info };
use lambda_runtime::{ Error, LambdaEvent };
use super::disconnect::DisconnectRoute;
use super::connect::ConnectRoute;
use super::default::DefaultRoute;
use super::create::CreateRoute;
use super::join::JoinRoute;
use super::turn::TurnRoute;
use super::super::api::apitrait::{ Api };
use super::super::database::dbtrait::{ Database };
use super::route::Route;

pub struct EndpointRouter<D: Database + Sync, A: Api + Sync> {
    database: D,
    api: A,
}

impl <D: Database + Sync, A: Api + Sync> EndpointRouter<D, A> {
    /// Creates a new endpoint router
    /// 
    /// @param database - the database to store and load matches from
    /// @param api - the api to use to push data back to users
    pub fn new(
        database: D,
        api: A,
    ) -> Self {
        Self {
            database: database,
            api: api,
        }
    }
}

impl <D: Database + Sync, A: Api + Sync> Route for EndpointRouter<D, A> {
    /// Routes incomming lambda request to the proper event handler for
    /// its websocket route
    /// 
    /// @param event - the lambda event received from api gateway\
    /// @return an immediate response to api-gateway
    async fn handle_request(
        &self,
        event: LambdaEvent<ApiGatewayWebsocketProxyRequest>,
    ) -> Result<ApiGatewayProxyResponse, Error> {
        let ctx = event.payload.request_context.clone();
        let route_key = ctx.route_key.as_deref().unwrap_or("$default");
        let connection_id = ctx.connection_id.unwrap_or_default();

        info!("Client route_key: {}", route_key);

        match route_key {
            "$connect" => {
                info!("Client connected: {}", connection_id);
                return ConnectRoute::new().handle_request(event).await;
            },
            "$disconnect" => {
                info!("Client disconnected: {}", connection_id);
                return DisconnectRoute::new().handle_request(event).await;
            },
            "join" => {
                info!("Client joined: {}", connection_id);
                return JoinRoute::new(&self.database, &self.api).handle_request(event).await;
            },
            "create" => {
                info!("Client created: {}", connection_id);
                return CreateRoute::new(&self.database).handle_request(event).await;
            },
            "turn" => {
                info!("Client took turn: {}", connection_id);
                return TurnRoute::new(&self.database, &self.api).handle_request(event).await;
            },
            _ => {
                info!("Unmapped endpoint, ignoring: {}", connection_id);
                return DefaultRoute::new().handle_request(event).await;
            },
        }
    }
}