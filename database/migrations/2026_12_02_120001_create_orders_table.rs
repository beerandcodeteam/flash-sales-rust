use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.engine("InnoDB");
            table.id();
            table.foreign_id("event_id").constrained().cascade_on_delete();
            table.string("email");
            table.tiny_integer("quantity").unsigned();
            table.integer("total_cents").unsigned();
            table.timestamps();

            table.unique(["event_id", "email"]).name("orders_event_id_email_unique");
            table.check("orders_quantity_check", col("quantity").between(1, 4));
        })
        .await
}
