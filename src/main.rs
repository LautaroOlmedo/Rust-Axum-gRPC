use std::sync::Arc;

use tonic::transport::Server;

mod application;
mod domain;
mod infrastructure;
mod ports;

use application::user_service::UserServiceImpl;
use infrastructure::grpc::proto::user_service_server::UserServiceServer;
use infrastructure::grpc::user_handler::UserGrpcHandler;
use infrastructure::persistence::in_memory::InMemoryUserRepository;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;

    // Outgoing adapter
    let repository = Arc::new(InMemoryUserRepository::new());

    // Application service (use case)
    let service = Arc::new(UserServiceImpl::new(repository));

    // Incoming adapter
    let grpc_handler = UserGrpcHandler::new(service);

    println!("gRPC server listening on {addr}");

    Server::builder()
        .add_service(UserServiceServer::new(grpc_handler))
        .serve(addr)
        .await?;

    Ok(())
}
