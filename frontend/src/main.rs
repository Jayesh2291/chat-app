mod auth;
mod chat_ui;
mod websocket_client;

use tokio::io::{AsyncBufReadExt, BufReader};

const API_BASE: &str = "http://127.0.0.1:8080";
const WS_BASE: &str = "ws://127.0.0.1:8080/ws";

async fn prompt(label: &str, lines: &mut tokio::io::Lines<BufReader<tokio::io::Stdin>>) -> String {
    print!("{label}");
    use std::io::Write;
    std::io::stdout().flush().ok();
    lines.next_line().await.ok().flatten().unwrap_or_default()
}

#[tokio::main]
async fn main() {
    chat_ui::print_banner();

    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();

    let username = prompt("Username: ", &mut lines).await;
    let password = prompt("Password: ", &mut lines).await;
    let choice = prompt("Register (r) or Login (l)? ", &mut lines).await;

    if choice.trim().eq_ignore_ascii_case("r") {
        if let Err(e) = auth::register(API_BASE, &username, &password).await {
            eprintln!("{e}");
            return;
        }
        println!("Registered successfully.");
    }

    let token = match auth::login(API_BASE, &username, &password).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    if let Err(e) = websocket_client::run_chat(WS_BASE, &token, lines).await {
        eprintln!("{e}");
    }
}
