use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "matches",
            &[
                ("id", ColType::PkAuto),
                ("match_title", ColType::String),
                ("match_date", ColType::String),
                ("format", ColType::String),
                ("venue", ColType::StringNull),
                ("team_a", ColType::String),
                ("team_b", ColType::String),
                ("status", ColType::String),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "matches").await
    }
}
