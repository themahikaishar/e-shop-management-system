pub mod constances;
pub mod database;
pub mod errors;
pub mod libs;
pub mod middlewares;
pub mod modules;

pub mod tests;

use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    database::init_database().await.unwrap();
    
    // let address = SocketAddr::from(([127, 0, 0, 1], 8080));
    let address = SocketAddr::from(([0, 0, 0, 0], 8080));


    println!("Listening: {address:?}");

    let listener = TcpListener::bind(&address).await.unwrap();
    
    axum::serve(listener, modules::all_routes()).await.unwrap();
}