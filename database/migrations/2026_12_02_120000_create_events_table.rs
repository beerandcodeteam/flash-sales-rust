use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("events", |table| {
            table.engine("InnoDB");
            table.id();
            table.string("name");
            table.integer("price_cents").unsigned();
            table.integer("total_tickets").unsigned();
            table.integer("remaining_tickets").unsigned();
            table.timestamps();

            table.check("events_remaining_tickets_check", col("remaining_tickets").ge(0));
        })
        .await
}
