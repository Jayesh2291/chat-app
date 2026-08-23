use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use dotenv::dotenv;
use std::env;

use crate::auth::hash_password;
use crate::models::{NewUser, User};
use crate::schema::users;

pub fn establish_connection() -> SqliteConnection {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "chat.db".to_string());
    SqliteConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

pub fn init_db() {
    let mut conn = establish_connection();
    diesel::sql_query(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            password_hash TEXT NOT NULL
        )",
    )
    .execute(&mut conn)
    .expect("Failed to initialize database schema");
}

pub fn create_user(
    conn: &mut SqliteConnection,
    username: &str,
    password: &str,
) -> Result<User, diesel::result::Error> {
    let password_hash =
        hash_password(password).map_err(|_| diesel::result::Error::RollbackTransaction)?;
    let new_user = NewUser {
        username,
        password_hash: &password_hash,
    };

    diesel::insert_into(users::table)
        .values(&new_user)
        .execute(conn)?;

    users::table
        .filter(users::username.eq(username))
        .first(conn)
}

pub fn get_user_by_username(
    conn: &mut SqliteConnection,
    username: &str,
) -> Result<User, diesel::result::Error> {
    users::table
        .filter(users::username.eq(username))
        .first(conn)
}
