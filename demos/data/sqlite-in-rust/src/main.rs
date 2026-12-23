//! The same file for two databases: Turso, written in Rust, and SQLite, in C.
//! usage: sqlite-in-rust <ask|share|limits>

use std::error::Error;
use turso::{Builder, Connection, Value};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

const FILE: &str = "/tmp/kitchen.db";

fn show(value: Value) -> String {
    match value {
        Value::Null => "nothing".to_string(),
        Value::Integer(n) => n.to_string(),
        Value::Real(n) => format!("{n:.1}"),
        Value::Text(text) => text,
        Value::Blob(bytes) => format!("{} bytes", bytes.len()),
    }
}

/// Prints the question and each row of the answer.
async fn ask(db: &Connection, question: &str) -> Result {
    println!("> {question}");
    let mut rows = db.query(question, ()).await?;
    while let Some(row) = rows.next().await? {
        let cells = (0..row.column_count()).map(|i| Ok(show(row.get_value(i)?)));
        println!("  {}", cells.collect::<Result<Vec<_>>>()?.join(" | "));
    }
    Ok(())
}

async fn kitchen() -> Result<Connection> {
    for end in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{FILE}{end}"));
    }
    let db = Builder::new_local(FILE).build().await?.connect()?;
    for order in [
        "CREATE TABLE dish (id INTEGER PRIMARY KEY, name TEXT, country TEXT)",
        "CREATE TABLE review (dish INTEGER, stars INTEGER)",
        "INSERT INTO dish VALUES (1,'Arepa','Colombia'), (2,'Ramen','Japan'), (3,'Paella','Spain')",
        "INSERT INTO review VALUES (1,5), (1,4), (2,5), (2,5), (3,3)",
    ] {
        db.execute(order, ()).await?;
    }
    Ok(db)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result {
    let db = kitchen().await?;
    match std::env::args().nth(1).as_deref() {
        Some("share") => {
            ask(&db, "PRAGMA wal_checkpoint(TRUNCATE)").await?;
            drop(db);
            let original = rusqlite::Connection::open(FILE)?;
            println!("Written by Turso, in Rust.");
            println!("Read by SQLite {}, in C:", rusqlite::version());
            let mut question = original.prepare("SELECT name, country FROM dish ORDER BY name")?;
            let rows = question.query_map([], |row| {
                Ok(format!(
                    "  {} | {}",
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?
                ))
            })?;
            for row in rows {
                println!("{}", row?);
            }
            let health: String = original.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
            println!("Is the file healthy? {health}");
        }
        Some("limits") => {
            for question in [
                "SELECT name, rank() OVER (ORDER BY name) FROM dish",
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3) SELECT i FROM n",
                "VACUUM",
                "SELECT nmae FROM dish",
            ] {
                if let Err(error) = ask(&db, question).await {
                    println!("  error: {error}");
                }
            }
        }
        _ => {
            ask(&db, "SELECT name FROM dish WHERE country <> 'Japan'").await?;
            ask(
                &db,
                "SELECT name, avg(stars), count(*) FROM dish JOIN review ON dish.id = review.dish \
                 GROUP BY name ORDER BY avg(stars) DESC",
            )
            .await?;
            ask(&db, "EXPLAIN QUERY PLAN SELECT * FROM dish WHERE id = 2").await?;
        }
    }
    Ok(())
}
