use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Message::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Message::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Message::AccountId).integer().not_null())
                    .col(ColumnDef::new(Message::Direction).string().not_null())
                    .col(ColumnDef::new(Message::MsgType).string().not_null())
                    .col(ColumnDef::new(Message::FromUser).string().not_null())
                    .col(ColumnDef::new(Message::ToUser).string().not_null())
                    .col(ColumnDef::new(Message::MsgId).big_integer().null())
                    .col(ColumnDef::new(Message::Content).text().null())
                    .col(ColumnDef::new(Message::Event).string().null())
                    .col(ColumnDef::new(Message::EventKey).string().null())
                    .col(ColumnDef::new(Message::MediaId).string().null())
                    .col(ColumnDef::new(Message::Raw).text().not_null())
                    .col(
                        ColumnDef::new(Message::CreatedAt)
                            .timestamp()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk_messages_account")
                            .from(Message::Table, Message::AccountId)
                            .to(Account::Table, Account::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .name("idx_messages_account_created")
                    .table(Message::Table)
                    .col(Message::AccountId)
                    .col(Message::CreatedAt)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Message::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Message {
    Table,
    Id,
    AccountId,
    Direction,
    MsgType,
    FromUser,
    ToUser,
    MsgId,
    Content,
    Event,
    EventKey,
    MediaId,
    Raw,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Account {
    Table,
    Id,
}
