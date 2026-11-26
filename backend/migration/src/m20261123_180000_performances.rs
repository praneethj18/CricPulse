use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "team_players",
            &[
                ("id", ColType::PkAuto),
                ("team_id", ColType::BigInteger),
                ("player_id", ColType::BigInteger),
            ],
            &[("teams", "team_id"), ("players", "player_id")],
        )
        .await?;
        create_table(
            m,
            "performances",
            &[
                ("id", ColType::PkAuto),
                ("match_id", ColType::BigInteger),
                ("player_id", ColType::BigInteger),
                ("innings", ColType::BigInteger),
                ("runs", ColType::BigInteger),
                ("balls_faced", ColType::BigInteger),
                ("fours", ColType::BigInteger),
                ("sixes", ColType::BigInteger),
                ("dismissal", ColType::StringNull),
                ("balls_bowled", ColType::BigInteger),
                ("runs_conceded", ColType::BigInteger),
                ("wickets", ColType::BigInteger),
                ("maidens", ColType::BigInteger),
                ("catches", ColType::BigInteger),
                ("run_outs", ColType::BigInteger),
                ("stumpings", ColType::BigInteger),
            ],
            &[("matches", "match_id"), ("players", "player_id")],
        )
        .await?;

        let mut team_players_index = Index::create();
        team_players_index
            .name("uq_team_players")
            .table("team_players")
            .col("team_id")
            .col("player_id")
            .unique();
        m.create_index(team_players_index).await?;
        let mut performance_index = Index::create();
        performance_index
            .name("uq_performance_match_player_innings")
            .table("performances")
            .col("match_id")
            .col("player_id")
            .col("innings")
            .unique();
        m.create_index(performance_index).await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "performances").await?;
        drop_table(m, "team_players").await
    }
}
