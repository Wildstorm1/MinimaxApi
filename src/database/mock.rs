/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::dbtrait::{ Database, StoreRequest, StoreResponse, GetRequest, GetResponse };

pub struct MockDatabase {}

impl MockDatabase {
    pub fn new() -> Self {
        Self {}
    }
}

impl Database for MockDatabase {
    async fn store(&self, request: StoreRequest) -> StoreResponse {
        StoreResponse {
            success: true,
        }
    }

    async fn get(&self, request: GetRequest) -> GetResponse {
        GetResponse {
            success: true,
            record: None,
            checksum: None,
        }
    }
}