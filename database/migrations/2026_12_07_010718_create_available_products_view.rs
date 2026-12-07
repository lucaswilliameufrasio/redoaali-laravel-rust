use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(
        tx,
        "ALTER TABLE cart_items DROP CONSTRAINT cart_items_produto_id_fkey;
         ALTER TABLE cart_items ADD COLUMN name_product text;
         UPDATE cart_items c SET name_product = p.name_product FROM produtos p WHERE p.id = c.produto_id;
         ALTER TABLE cart_items ALTER COLUMN name_product SET NOT NULL;
         CREATE VIEW available_products AS
         SELECT p.id, p.name_product, p.amount, p.available_from, p.available_until,
                a.name_place, a.address, u.business_name
         FROM produtos p JOIN enderecos a ON a.id = p.id_local
         JOIN users u ON u.id = p.userowner_id
         WHERE p.amount > 0 AND u.status AND u.permission_access = 2
            AND p.available_from <= statement_timestamp()
            AND p.available_until > statement_timestamp();"
    ).unprepared().await.map(|_| ())
}
