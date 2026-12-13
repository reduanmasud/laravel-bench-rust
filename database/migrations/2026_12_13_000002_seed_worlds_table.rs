use laravel::db::{AssertSqlSafe, Transaction};

use crate::models::WORLD_COUNT;

// Every runtime seeds the same rows: random_number = (id * 7919) % 10000 + 1...
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for start in (1..=WORLD_COUNT).step_by(1000) {
        let values: Vec<String> = (start..(start + 1000).min(WORLD_COUNT + 1))
            .map(|id| format!("({id},{})", id * 7919 % 10000 + 1))
            .collect();

        let sql = format!("insert into worlds (id, random_number) values {}", values.join(","));
        tx.query(AssertSqlSafe(sql)).statement().await?;
    }

    Ok(())
}
