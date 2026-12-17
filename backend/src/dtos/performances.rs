use ts_rs::TS;

#[derive(serde::Serialize, serde::Deserialize, TS, Clone, utoipa::ToSchema)]
pub struct PerformanceDto {
    #[ts(type = "number")]
    pub id: i32,
    #[ts(type = "number")]
    pub player_id: i32,
    #[ts(type = "number")]
    pub runs: i32,
    #[ts(type = "number")]
    pub wickets: i32,
}

impl From<crate::models::_entities::performances::Model> for PerformanceDto {
    fn from(model: crate::models::_entities::performances::Model) -> Self {
        Self {
            id: model.id,
            player_id: model.player_id,
            runs: model.runs,
            wickets: model.wickets,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, TS, Clone, utoipa::ToSchema)]
pub struct SavePerformance {
    #[schema(minimum = 1, maximum = 2147483647)]
    #[ts(type = "number")]
    pub player_id: i64,
    #[schema(minimum = 0, maximum = 2147483647)]
    #[ts(type = "number")]
    pub runs: i64,
    #[schema(minimum = 0, maximum = 2147483647)]
    #[ts(type = "number")]
    pub wickets: i64,
}
