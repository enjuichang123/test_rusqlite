use rusqlite::{Connection, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

#[derive(Debug, Serialize, Deserialize)]
struct MyStruct {
    data: String,
    num: usize,
}

/* ---------------- Compression helpers ---------------- */

fn encode_struct(value: &MyStruct) -> Vec<u8> {
    // Serialize → CBOR
    let cbor = serde_cbor::to_vec(value).unwrap();

    // Compress → zstd (level 3 = good default)
    zstd::encode_all(&cbor[..], 3).unwrap()
}

fn decode_struct(bytes: &[u8]) -> MyStruct {
    // Decompress
    let decompressed = zstd::decode_all(bytes).unwrap();

    // Deserialize
    serde_cbor::from_slice(&decompressed).unwrap()
}

/* ---------------- CRUD operations ---------------- */

fn create_table(conn: &Connection) -> Result<()> {
    conn.execute(
        r#"
        CREATE TABLE IF NOT EXISTS blobs (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            data  BLOB NOT NULL
        )
        "#,
        [],
    )?;
    Ok(())
}

fn insert(conn: &Connection, value: &MyStruct) -> Result<i64> {
    let encoded = encode_struct(value);

    conn.execute("INSERT INTO blobs (data) VALUES (?1)", [&encoded])?;

    Ok(conn.last_insert_rowid())
}

fn read(conn: &Connection, id: i64) -> Result<MyStruct> {
    let blob: Vec<u8> = conn.query_row("SELECT data FROM blobs WHERE id = ?1", [id], |row| {
        row.get(0)
    })?;

    Ok(decode_struct(&blob))
}

fn update(conn: &Connection, id: i64, value: &MyStruct) -> Result<()> {
    let encoded = encode_struct(value);

    conn.execute("UPDATE blobs SET data = ?1 WHERE id = ?2", (&encoded, id))?;

    Ok(())
}

fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM blobs WHERE id = ?1", [id])?;
    Ok(())
}

/* ---------------- Demo ---------------- */

fn main() -> Result<()> {
    let conn = Connection::open("test.db")?;
    create_table(&conn)?;

    // ---- CREATE ----
    let original = MyStruct {
        data: "Hello zstd + SQLite".repeat(10),
        num: 42,
    };

    let id = insert(&conn, &original)?;
    println!("Inserted row id = {id}");

    // ---- READ ----
    let loaded = read(&conn, id)?;
    println!("Loaded: {loaded:?}");

    // ---- UPDATE ----
    let updated = MyStruct {
        data: "Updated data".to_string(),
        num: 99,
    };

    update(&conn, id, &updated)?;
    let loaded = read(&conn, id)?;
    println!("After update: {loaded:?}",);

    // ---- DELETE ----
    delete(&conn, id)?;
    println!("Deleted row {id}");

    Ok(())
}
