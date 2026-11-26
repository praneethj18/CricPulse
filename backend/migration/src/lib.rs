#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;

mod m20261123_161206_players;
mod m20261123_164343_teams;
mod m20261123_172950_matches;
mod m20261123_180000_performances;
mod m20261124_000001_enforce_scorecard_foreign_keys;
mod m20261124_100000_simplify_players_and_performances;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261123_161206_players::Migration),
            Box::new(m20261123_164343_teams::Migration),
            Box::new(m20261123_172950_matches::Migration),
            Box::new(m20261123_180000_performances::Migration),
            Box::new(m20261124_000001_enforce_scorecard_foreign_keys::Migration),
            Box::new(m20261124_100000_simplify_players_and_performances::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
