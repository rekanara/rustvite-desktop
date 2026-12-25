//! The example resource. Copy this folder to start a new feature:
//! `commands` (thin IPC) -> `service` (rules) -> `repo` (SQL).

pub mod commands;
mod model;
mod repo;
pub mod service;

pub use model::*;
