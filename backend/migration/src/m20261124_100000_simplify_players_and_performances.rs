use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

async fn execute(manager: &SchemaManager<'_>, sql: &str) -> Result<(), DbErr> {
    manager.get_connection().execute_unprepared(sql).await?;
    Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Rebuild into two application tables while retaining player IDs,
        // names, roles, and each performance's ID, player, runs, and wickets.
        // The development database is copied before this migration is applied.
        execute(
            manager,
            "CREATE TABLE players_rebuilt (
                id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                name varchar NOT NULL,
                role varchar NOT NULL
            )",
        )
        .await?;
        execute(
            manager,
            "INSERT INTO players_rebuilt (id, name, role)
             SELECT id, full_name, role FROM players",
        )
        .await?;
        execute(
            manager,
            "CREATE TABLE performances_rebuilt (
                id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
                player_id INTEGER NOT NULL REFERENCES players_rebuilt(id) ON DELETE CASCADE ON UPDATE CASCADE,
                runs INTEGER NOT NULL,
                wickets INTEGER NOT NULL
            )",
        )
        .await?;
        execute(
            manager,
            "INSERT INTO performances_rebuilt (id, player_id, runs, wickets)
             SELECT id, player_id, runs, wickets FROM performances",
        )
        .await?;

        // These older tables are intentionally omitted from the new schema.
        // Their original records remain in the untouched source database.
        execute(manager, "DROP TABLE team_players").await?;
        execute(manager, "DROP TABLE performances").await?;
        execute(manager, "DROP TABLE matches").await?;
        execute(manager, "DROP TABLE teams").await?;
        execute(manager, "DROP TABLE users").await?;
        execute(manager, "DROP TABLE players").await?;
        execute(manager, "ALTER TABLE players_rebuilt RENAME TO players").await?;
        execute(
            manager,
            "ALTER TABLE performances_rebuilt RENAME TO performances",
        )
        .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "This data-reducing schema migration is irreversible; restore the source database backup instead."
                .to_string(),
        ))
    }
}
