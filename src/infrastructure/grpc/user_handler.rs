use std::sync::Arc;

use tonic::{Request, Response, Status};

use crate::domain::error::DomainError;
use crate::ports::incoming::UserService;

use super::proto::user_service_server::UserService as GrpcUserService;
use super::proto::{
    CreateUserRequest, DeleteUserRequest, DeleteUserResponse, GetUserRequest, ListUsersRequest,
    ListUsersResponse, UpdateUserRequest, UserResponse,
};

pub struct UserGrpcHandler {
    service: Arc<dyn UserService>,
}

impl UserGrpcHandler {
    pub fn new(service: Arc<dyn UserService>) -> Self {
        Self { service }
    }
}

fn domain_error_to_status(err: DomainError) -> Status {
    match err {
        DomainError::NotFound(msg) => Status::not_found(msg),
        DomainError::ValidationError(msg) => Status::invalid_argument(msg),
        DomainError::Conflict(msg) => Status::already_exists(msg),
    }
}

#[tonic::async_trait]
impl GrpcUserService for UserGrpcHandler {
    async fn create_user(
        &self,
        request: Request<CreateUserRequest>,
    ) -> Result<Response<UserResponse>, Status> {
        let req = request.into_inner();
        let user = self
            .service
            .create_user(req.name, req.email)
            .await
            .map_err(domain_error_to_status)?;

        Ok(Response::new(UserResponse {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            created_at: user.created_at.to_rfc3339(),
        }))
    }

    async fn get_user(
        &self,
        request: Request<GetUserRequest>,
    ) -> Result<Response<UserResponse>, Status> {
        let req = request.into_inner();
        let id = req
            .id
            .parse()
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        let user = self
            .service
            .get_user(id)
            .await
            .map_err(domain_error_to_status)?;

        Ok(Response::new(UserResponse {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            created_at: user.created_at.to_rfc3339(),
        }))
    }

    async fn update_user(
        &self,
        request: Request<UpdateUserRequest>,
    ) -> Result<Response<UserResponse>, Status> {
        let req = request.into_inner();
        let id = req
            .id
            .parse()
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        let user = self
            .service
            .update_user(id, req.name, req.email)
            .await
            .map_err(domain_error_to_status)?;

        Ok(Response::new(UserResponse {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            created_at: user.created_at.to_rfc3339(),
        }))
    }

    async fn delete_user(
        &self,
        request: Request<DeleteUserRequest>,
    ) -> Result<Response<DeleteUserResponse>, Status> {
        let req = request.into_inner();
        let id = req
            .id
            .parse()
            .map_err(|_| Status::invalid_argument("Invalid UUID"))?;

        self.service
            .delete_user(id)
            .await
            .map_err(domain_error_to_status)?;

        Ok(Response::new(DeleteUserResponse {}))
    }

    async fn list_users(
        &self,
        _request: Request<ListUsersRequest>,
    ) -> Result<Response<ListUsersResponse>, Status> {
        let users = self
            .service
            .list_users()
            .await
            .map_err(domain_error_to_status)?;

        let users = users
            .into_iter()
            .map(|u| UserResponse {
                id: u.id.to_string(),
                name: u.name,
                email: u.email,
                created_at: u.created_at.to_rfc3339(),
            })
            .collect();

        Ok(Response::new(ListUsersResponse { users }))
    }
}
