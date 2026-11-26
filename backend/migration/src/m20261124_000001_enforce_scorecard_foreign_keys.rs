use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

async fn execute(m: &SchemaManager<'_>, sql: &str) -> Result<(), DbErr> {
    m.get_connection().execute_unprepared(sql).await?;
    Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // SQLite only permits foreign keys in CREATE TABLE. Rebuild the two
        // new CricPulse tables and copy any rows so existing scorecard data is
        // preserved while constraints become active.
        execute(
            m,
            "CREATE TABLE team_players_rebuilt (
                created_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                team_id INTEGER NOT NULL REFERENCES teams(id) ON DELETE CASCADE ON UPDATE CASCADE,
                player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE ON UPDATE CASCADE,
                UNIQUE(team_id, player_id)
            )",
        )
        .await?;
        execute(
            m,
            "INSERT INTO team_players_rebuilt (created_at, updated_at, id, team_id, player_id)
             SELECT created_at, updated_at, id, team_id, player_id FROM team_players",
        )
        .await?;
        execute(m, "DROP TABLE team_players").await?;
        execute(m, "ALTER TABLE team_players_rebuilt RENAME TO team_players").await?;

        execute(
            m,
            "CREATE TABLE performances_rebuilt (
                created_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
                id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE ON UPDATE CASCADE,
                player_id INTEGER NOT NULL REFERENCES players(id) ON DELETE CASCADE ON UPDATE CASCADE,
                innings INTEGER NOT NULL,
                runs INTEGER NOT NULL,
                balls_faced INTEGER NOT NULL,
                fours INTEGER NOT NULL,
                sixes INTEGER NOT NULL,
                dismissal varchar NULL,
                balls_bowled INTEGER NOT NULL,
                runs_conceded INTEGER NOT NULL,
                wickets INTEGER NOT NULL,
                maidens INTEGER NOT NULL,
                catches INTEGER NOT NULL,
                run_outs INTEGER NOT NULL,
                stumpings INTEGER NOT NULL,
                UNIQUE(match_id, player_id, innings)
            )",
        )
        .await?;
        execute(
            m,
            "INSERT INTO performances_rebuilt
             (created_at, updated_at, id, match_id, player_id, innings, runs, balls_faced, fours, sixes, dismissal,
              balls_bowled, runs_conceded, wickets, maidens, catches, run_outs, stumpings)
             SELECT created_at, updated_at, id, match_id, player_id, innings, runs, balls_faced, fours, sixes, dismissal,
                    balls_bowled, runs_conceded, wickets, maidens, catches, run_outs, stumpings
             FROM performances",
        )
        .await?;
        execute(m, "DROP TABLE performances").await?;
        execute(m, "ALTER TABLE performances_rebuilt RENAME TO performances").await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        // The previous migration already owns these relations. Keep the data
        // intact on rollback; the earlier migration's down handles the drop.
        let _ = m;
        Ok(())
    }
}
