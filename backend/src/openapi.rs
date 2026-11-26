use crate::{
    controllers::{performances, players},
    dtos::{
        common::ApiError,
        performances::{PerformanceDto, SavePerformance},
        players::{CreatePlayer, PlayerDto, UpdatePlayer},
    },
};

#[derive(utoipa::ToSchema)]
pub struct PlayerPageSchema {
    pub items: Vec<PlayerDto>,
    pub page: u64,
    pub page_size: u64,
    pub total_pages: u64,
    pub total_items: u64,
}

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        players::list,
        players::get_one,
        players::create,
        players::update,
        players::remove,
        performances::list,
        performances::get_one,
        performances::create,
        performances::update,
        performances::remove
    ),
    components(schemas(
        PlayerDto,
        CreatePlayer,
        UpdatePlayer,
        PerformanceDto,
        SavePerformance,
        ApiError,
        PlayerPageSchema
    )),
    tags(
        (name = "Players", description = "Player registration and management"),
        (name = "Performances", description = "Player performance records")
    )
)]
pub struct ApiDoc;
