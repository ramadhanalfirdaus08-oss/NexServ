//! NexServ backend library — all modules are exposed for integration tests.

pub mod auth;
pub mod config;
pub mod db;
pub mod dto;
pub mod errors;
pub mod fs_store;
pub mod handlers;
pub mod metrics;
pub mod network_info;
pub mod photo_index;
pub mod routes;
pub mod settings_store;
pub mod state;
pub mod system_info;
