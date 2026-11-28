/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use serde::{ Serialize, Deserialize };
use std::future::Future;
use super::super::game::state::GameState;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Player {
    pub is_ai: bool,
    pub avatar: String,
    pub player_id: String,
    pub connection_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Record {
    pub state: GameState,
    pub connections: Vec<Player>,
}

pub type Checksum = Vec<u8>;

pub struct StoreRequest {
    pub room_id: String,
    pub record: Record,
    pub checksum: Option<Checksum>,
}

pub struct StoreResponse {
    pub success: bool,
}

pub struct GetRequest {
    pub room_id: String,
}

pub struct GetResponse {
    pub success: bool,
    pub record: Option<Record>,
    pub checksum: Option<Checksum>,
}

/// Interface over a database that stores game state
pub trait Database {
    /// Store the record under 'room_id'
    /// 
    /// @param request - the request to store a record in the db
    /// @return the result of storing a record in the db
    /// @note - the item is only updated if the checksum matches the given checksum
    fn store(&self, request: StoreRequest) -> impl Future<Output = StoreResponse> + Send;

    /// Fetches the record under 'room_id'
    /// 
    /// @param request - the request to get a record from the db
    /// @return the result of getting a record from the db
    fn get(&self, request: GetRequest) -> impl Future<Output = GetResponse> + Send;
}