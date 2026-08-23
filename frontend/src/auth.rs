use serde::Serialize;

#[derive(Serialize)]
struct Credentials<'a> {
    username: &'a str,
    password: &'a str,
}

pub async fn register(base_url: &str, username: &str, password: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{base_url}/register"))
        .json(&Credentials { username, password })
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        Ok(())
    } else {
        Err(format!("registration failed: {}", res.status()))
    }
}

pub async fn login(base_url: &str, username: &str, password: &str) -> Result<String, String> {
    let client = reqwest::Client::new();
    let res = client
        .post(format!("{base_url}/login"))
        .json(&Credentials { username, password })
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.status().is_success() {
        res.json::<String>().await.map_err(|e| e.to_string())
    } else {
        Err(format!("login failed: {}", res.status()))
    }
}
