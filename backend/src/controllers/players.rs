use axum::http::StatusCode;
use loco_rs::prelude::*;

use crate::{
    dtos::{
        common::ApiError,
        players::{CreatePlayer, PlayerDto, UpdatePlayer},
    },
    models::_entities::players::{ActiveModel, Column, Entity},
};

fn invalid(message: &str) -> Response {
    let body = ApiError {
        code: "invalid_request".to_string(),
        message: message.to_string(),
        details: None,
    };
    (StatusCode::BAD_REQUEST, Json(body)).into_response()
}

fn not_found() -> Response {
    let body = ApiError {
        code: "not_found".to_string(),
        message: "Player not found".to_string(),
        details: None,
    };
    (StatusCode::NOT_FOUND, Json(body)).into_response()
}

fn valid(name: &str, role: &str) -> bool {
    !name.trim().is_empty() && matches!(role, "Batsman" | "Bowler")
}

#[debug_handler]
#[utoipa::path(
    get,
    path = "/api/players",
    operation_id = "list_players",
    tag = "Players",
    params(
        ("page" = Option<u64>, Query, description = "Page number (default 1)"),
        ("page_size" = Option<u64>, Query, description = "Items per page (default 25)")
    ),
    responses((status = 200, description = "Paginated players", body = crate::openapi::PlayerPageSchema))
)]
pub(crate) async fn list(
    State(ctx): State<AppContext>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Json<crate::dtos::common::Page<PlayerDto>>> {
    let result = query::paginate(
        &ctx.db,
        Entity::find().order_by_asc(Column::Id),
        None,
        &pagination,
    )
    .await?;

    Ok(Json(crate::dtos::common::Page::from_query(result)))
}

#[debug_handler]
#[utoipa::path(
    get,
    path = "/api/players/{id}",
    operation_id = "get_player",
    tag = "Players",
    params(("id" = i32, Path, description = "Player ID")),
    responses(
        (status = 200, description = "Player found", body = PlayerDto),
        (status = 404, description = "Player not found", body = ApiError)
    )
)]
pub(crate) async fn get_one(
    State(ctx): State<AppContext>,
    Path(id): Path<i32>,
) -> Result<Response> {
    let Some(player) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    Ok(Json(PlayerDto::from(player)).into_response())
}

#[debug_handler]
#[utoipa::path(
    post,
    path = "/api/players",
    operation_id = "create_player",
    tag = "Players",
    request_body = CreatePlayer,
    responses(
        (status = 201, description = "Player created", body = PlayerDto),
        (status = 400, description = "Invalid player", body = ApiError)
    )
)]
pub(crate) async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<CreatePlayer>,
) -> Result<Response> {
    if !valid(&params.name, &params.role) {
        return Ok(invalid(
            "Name is required and role must be Batsman or Bowler.",
        ));
    }

    let player = ActiveModel {
        name: Set(params.name.trim().to_string()),
        role: Set(params.role),
        ..Default::default()
    }
    .insert(&ctx.db)
    .await?;

    Ok((StatusCode::CREATED, Json(PlayerDto::from(player))).into_response())
}

#[debug_handler]
#[utoipa::path(
    put,
    path = "/api/players/{id}",
    operation_id = "update_player",
    tag = "Players",
    params(("id" = i32, Path, description = "Player ID")),
    request_body = UpdatePlayer,
    responses(
        (status = 200, description = "Player updated", body = PlayerDto),
        (status = 400, description = "Invalid player", body = ApiError),
        (status = 404, description = "Player not found", body = ApiError)
    )
)]
pub(crate) async fn update(
    State(ctx): State<AppContext>,
    Path(id): Path<i32>,
    Json(params): Json<UpdatePlayer>,
) -> Result<Response> {
    if !valid(&params.name, &params.role) {
        return Ok(invalid(
            "Name is required and role must be Batsman or Bowler.",
        ));
    }

    let Some(player) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    let mut player = player.into_active_model();
    player.name = Set(params.name.trim().to_string());
    player.role = Set(params.role);

    let player = player.update(&ctx.db).await?;

    Ok(Json(PlayerDto::from(player)).into_response())
}

#[debug_handler]
#[utoipa::path(
    delete,
    path = "/api/players/{id}",
    operation_id = "delete_player",
    tag = "Players",
    params(("id" = i32, Path, description = "Player ID")),
    responses(
        (status = 204, description = "Player deleted with its performance records"),
        (status = 404, description = "Player not found", body = ApiError)
    )
)]
pub(crate) async fn remove(State(ctx): State<AppContext>, Path(id): Path<i32>) -> Result<Response> {
    let Some(player) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    player.delete(&ctx.db).await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/players")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(get_one))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
}
