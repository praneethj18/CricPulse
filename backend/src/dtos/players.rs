use ts_rs::TS;

#[derive(serde::Serialize, serde::Deserialize, TS, utoipa::ToSchema)]
pub struct PlayerDto {
    #[ts(type = "number")]
    pub id: i32,
    pub name: String,
    pub role: String,
}

impl From<crate::models::_entities::players::Model> for PlayerDto {
    fn from(model: crate::models::_entities::players::Model) -> Self {
        Self {
            id: model.id,
            name: model.name,
            role: model.role,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, TS, utoipa::ToSchema)]
pub struct CreatePlayer {
    pub name: String,
    pub role: String,
}

#[derive(serde::Serialize, serde::Deserialize, TS, utoipa::ToSchema)]
pub struct UpdatePlayer {
    pub name: String,
    pub role: String,
}
