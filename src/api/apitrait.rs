/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use std::future::Future;
use super::super::game::state::Room;

pub struct SendRoomRequest {
    pub connection_id: String,
    pub room: Room,
}

pub struct SendRoomResponse {
    pub success: bool,
}

/// Interface over an api which is able to push to a user
pub trait Api {
    /// Store the record under 'room_id'
    /// 
    /// @param request - the request to send to a connection
    /// @return the result of sending to a connection
    fn send_room(&self, request: SendRoomRequest) -> impl Future<Output = SendRoomResponse> + Send;
}