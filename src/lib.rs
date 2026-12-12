mod app;
pub mod config;
mod console;
pub mod course;
pub mod http;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod site;
pub mod solutions;
pub mod testing;

pub use app::{configure, create};
