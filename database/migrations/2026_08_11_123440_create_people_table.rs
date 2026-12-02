use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("people", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name");
            table.string("codice_fiscale").unique();
            table.timestamps();
        })
        .await
}
