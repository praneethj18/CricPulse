use axum::http::StatusCode;
use loco_rs::prelude::*;

use crate::{
    dtos::{
        common::ApiError,
        performances::{PerformanceDto, SavePerformance},
    },
    models::_entities::{
        performances::{ActiveModel, Entity},
        players,
    },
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
        message: "Performance not found".to_string(),
        details: None,
    };
    (StatusCode::NOT_FOUND, Json(body)).into_response()
}

fn valid(params: &SavePerformance) -> bool {
    params.player_id > 0
        && params.player_id <= i64::from(i32::MAX)
        && (0..=i64::from(i32::MAX)).contains(&params.runs)
        && (0..=i64::from(i32::MAX)).contains(&params.wickets)
}

async fn player_exists(ctx: &AppContext, player_id: i32) -> Result<bool> {
    Ok(players::Entity::find_by_id(player_id)
        .one(&ctx.db)
        .await?
        .is_some())
}

fn values(params: SavePerformance) -> ActiveModel {
    ActiveModel {
        player_id: Set(params.player_id as i32),
        runs: Set(params.runs as i32),
        wickets: Set(params.wickets as i32),
        ..Default::default()
    }
}

#[debug_handler]
#[utoipa::path(
    get,
    path = "/api/performances",
    operation_id = "list_performances",
    tag = "Performances",
    responses((status = 200, description = "Performance records", body = [PerformanceDto]))
)]
pub(crate) async fn list(State(ctx): State<AppContext>) -> Result<Json<Vec<PerformanceDto>>> {
    let rows = Entity::find()
        .order_by_asc(crate::models::_entities::performances::Column::Id)
        .all(&ctx.db)
        .await?;

    Ok(Json(rows.into_iter().map(PerformanceDto::from).collect()))
}

#[debug_handler]
#[utoipa::path(
    get,
    path = "/api/performances/{id}",
    operation_id = "get_performance",
    tag = "Performances",
    params(("id" = i32, Path, description = "Performance ID")),
    responses(
        (status = 200, description = "Performance found", body = PerformanceDto),
        (status = 404, description = "Performance not found", body = ApiError)
    )
)]
pub(crate) async fn get_one(
    State(ctx): State<AppContext>,
    Path(id): Path<i32>,
) -> Result<Response> {
    let Some(row) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    Ok(Json(PerformanceDto::from(row)).into_response())
}

#[debug_handler]
#[utoipa::path(
    post,
    path = "/api/performances",
    operation_id = "create_performance",
    tag = "Performances",
    request_body = SavePerformance,
    responses(
        (status = 201, description = "Performance recorded", body = PerformanceDto),
        (status = 400, description = "Invalid player or score", body = ApiError)
    )
)]
pub(crate) async fn create(
    State(ctx): State<AppContext>,
    Json(params): Json<SavePerformance>,
) -> Result<Response> {
    if !valid(&params) {
        return Ok(invalid(
            "Player ID must be positive; runs and wickets cannot be negative.",
        ));
    }

    if !player_exists(&ctx, params.player_id as i32).await? {
        return Ok(invalid("Player does not exist."));
    }

    let row = values(params).insert(&ctx.db).await?;

    Ok((StatusCode::CREATED, Json(PerformanceDto::from(row))).into_response())
}

#[debug_handler]
#[utoipa::path(
    put,
    path = "/api/performances/{id}",
    operation_id = "update_performance",
    tag = "Performances",
    params(("id" = i32, Path, description = "Performance ID")),
    request_body = SavePerformance,
    responses(
        (status = 200, description = "Performance updated", body = PerformanceDto),
        (status = 400, description = "Invalid player or score", body = ApiError),
        (status = 404, description = "Performance not found", body = ApiError)
    )
)]
pub(crate) async fn update(
    State(ctx): State<AppContext>,
    Path(id): Path<i32>,
    Json(params): Json<SavePerformance>,
) -> Result<Response> {
    if !valid(&params) {
        return Ok(invalid(
            "Player ID must be positive; runs and wickets cannot be negative.",
        ));
    }

    if !player_exists(&ctx, params.player_id as i32).await? {
        return Ok(invalid("Player does not exist."));
    }

    let Some(row) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    let mut active = values(params);
    active.id = Set(row.id);

    let row = active.update(&ctx.db).await?;

    Ok(Json(PerformanceDto::from(row)).into_response())
}

#[debug_handler]
#[utoipa::path(
    delete,
    path = "/api/performances/{id}",
    operation_id = "delete_performance",
    tag = "Performances",
    params(("id" = i32, Path, description = "Performance ID")),
    responses(
        (status = 204, description = "Performance deleted"),
        (status = 404, description = "Performance not found", body = ApiError)
    )
)]
pub(crate) async fn remove(State(ctx): State<AppContext>, Path(id): Path<i32>) -> Result<Response> {
    let Some(row) = Entity::find_by_id(id).one(&ctx.db).await? else {
        return Ok(not_found());
    };

    row.into_active_model().delete(&ctx.db).await?;

    Ok(StatusCode::NO_CONTENT.into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/performances")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{id}", get(get_one))
        .add("/{id}", put(update))
        .add("/{id}", delete(remove))
}
