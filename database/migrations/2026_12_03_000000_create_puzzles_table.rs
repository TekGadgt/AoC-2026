use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("puzzles", |table| {
            table.id();
            table.tiny_integer("day").unsigned().unique();
            table.text("input");
            table.string("part_one").nullable();
            table.string("part_two").nullable();
            table.timestamps();
        })
        .await
}
