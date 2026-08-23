use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::io::BufReader;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::protocol::Message as WsMessage;

#[derive(Deserialize)]
struct Envelope {
    username: String,
    message: String,
}

pub async fn run_chat(
    ws_base: &str,
    token: &str,
    mut lines: tokio::io::Lines<BufReader<tokio::io::Stdin>>,
) -> Result<(), String> {
    let ws_url = format!("{ws_base}?token={token}");
    let (ws_stream, _) = connect_async(&ws_url)
        .await
        .map_err(|e| format!("websocket connection failed: {e}"))?;

    println!("Connected. Type a message and press Enter to send (Ctrl+C to quit).");

    let (mut write, mut read) = ws_stream.split();

    let recv_task = tokio::spawn(async move {
        use std::io::Write;
        while let Some(Ok(msg)) = read.next().await {
            if let WsMessage::Text(text) = msg {
                match serde_json::from_str::<Envelope>(&text) {
                    Ok(envelope) => println!("{}: {}", envelope.username, envelope.message),
                    Err(_) => println!("{text}"),
                }
                std::io::stdout().flush().ok();
            }
        }
    });

    let send_task = tokio::spawn(async move {
        while let Ok(Some(line)) = lines.next_line().await {
            if line.trim().is_empty() {
                continue;
            }
            if write.send(WsMessage::Text(line)).await.is_err() {
                break;
            }
        }
    });

    let _ = tokio::join!(recv_task, send_task);
    Ok(())
}
