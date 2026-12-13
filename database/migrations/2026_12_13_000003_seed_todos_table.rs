use laravel::db::{AssertSqlSafe, Transaction};

use crate::models::TODO_SEED_COUNT;

const ADJECTIVES: [&str; 10] = ["Quick", "Urgent", "Weekly", "Daily", "Small", "Big", "Late", "Early", "Easy", "Hard"];

const NOUNS: [&str; 20] = [
    "report", "invoice", "meeting", "review", "backup", "deploy", "email", "call", "budget", "design", "test",
    "release", "update", "cleanup", "refactor", "audit", "plan", "demo", "fix", "launch",
];

// Every runtime seeds the same todos: "<adjective> <noun> <id>", where adjective = (id * 7) % 10
// and noun = (id * 13) % 20, and every third one is done. Searching one noun finds 500 of them.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    const AT: &str = "'2026-12-13 00:00:00'";

    for start in (1..=TODO_SEED_COUNT).step_by(1000) {
        let values: Vec<String> = (start..(start + 1000).min(TODO_SEED_COUNT + 1))
            .map(|id| {
                let title = format!("{} {} {id}", ADJECTIVES[(id * 7 % 10) as usize], NOUNS[(id * 13 % 20) as usize]);
                let completed_at = if id % 3 == 0 { AT } else { "null" };
                format!("({id},'{title}',{completed_at},{AT},{AT})")
            })
            .collect();

        let sql = format!(
            "insert into todos (id, title, completed_at, created_at, updated_at) values {}",
            values.join(",")
        );
        tx.query(AssertSqlSafe(sql)).statement().await?;
    }

    Ok(())
}
