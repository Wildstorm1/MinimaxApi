/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::apitrait::{ Api, SendRoomRequest, SendRoomResponse };

pub struct MockApi {}

impl MockApi {
    pub fn new() -> Self {
        Self {}
    }
}

impl Api for MockApi {
    async fn send_room(&self, request: SendRoomRequest) -> SendRoomResponse {
        SendRoomResponse {
            success: true,
        }
    }
}