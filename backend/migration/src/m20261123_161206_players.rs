use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "players",
            &[
                ("id", ColType::PkAuto),
                ("full_name", ColType::String),
                ("country", ColType::String),
                ("role", ColType::String),
                ("batting_style", ColType::StringNull),
                ("bowling_style", ColType::StringNull),
                ("test_matches", ColType::BigInteger),
                ("test_runs", ColType::BigInteger),
                ("test_wickets", ColType::BigInteger),
                ("odi_matches", ColType::BigInteger),
                ("odi_runs", ColType::BigInteger),
                ("odi_wickets", ColType::BigInteger),
                ("t20i_matches", ColType::BigInteger),
                ("t20i_runs", ColType::BigInteger),
                ("t20i_wickets", ColType::BigInteger),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "players").await
    }
}
