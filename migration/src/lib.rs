pub use sea_orm_migration::prelude::*;

mod m20260602_000001_create_accounts;
mod m20260602_000002_create_messages;
mod m20260602_000003_create_access_tokens;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260602_000001_create_accounts::Migration),
            Box::new(m20260602_000002_create_messages::Migration),
            Box::new(m20260602_000003_create_access_tokens::Migration),
        ]
    }
}
