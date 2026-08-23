mod auth;
mod database;
mod models;
mod schema;
mod websocket;

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use serde::Deserialize;

use auth::{decode_jwt, generate_jwt, verify_password};
use database::{create_user, establish_connection, get_user_by_username};
use models::Credentials;
use websocket::{Broadcaster, MyWebSocket};

fn validate_credentials(creds: &Credentials) -> Result<(), &'static str> {
    if creds.username.trim().is_empty() || creds.password.is_empty() {
        return Err("Username and password must not be empty");
    }
    if creds.username.len() > 64 || creds.password.len() > 256 {
        return Err("Username or password too long");
    }
    Ok(())
}

async fn register_user(req: web::Json<Credentials>) -> impl Responder {
    if let Err(msg) = validate_credentials(&req) {
        return HttpResponse::BadRequest().body(msg);
    }
    let mut conn = establish_connection();
    match create_user(&mut conn, &req.username, &req.password) {
        Ok(user) => HttpResponse::Created().json(user),
        Err(_) => HttpResponse::InternalServerError().body("Error creating user"),
    }
}

async fn login_user(req: web::Json<Credentials>) -> impl Responder {
    if let Err(msg) = validate_credentials(&req) {
        return HttpResponse::BadRequest().body(msg);
    }
    let mut conn = establish_connection();
    match get_user_by_username(&mut conn, &req.username) {
        Ok(user) => match verify_password(&user.password_hash, &req.password) {
            Ok(true) => HttpResponse::Ok().json(generate_jwt(&user.username)),
            Ok(false) => HttpResponse::Unauthorized().body("Invalid credentials"),
            Err(_) => HttpResponse::InternalServerError().body("Error verifying password"),
        },
        Err(_) => HttpResponse::Unauthorized().body("Invalid credentials"),
    }
}

#[derive(Deserialize)]
struct WsAuthQuery {
    token: String,
}

async fn ws_route(
    req: HttpRequest,
    stream: web::Payload,
    query: web::Query<WsAuthQuery>,
    broadcaster: web::Data<Broadcaster>,
) -> actix_web::Result<HttpResponse> {
    match decode_jwt(&query.token) {
        Ok(claims) => actix_web_actors::ws::start(
            MyWebSocket::new(claims.sub, broadcaster.get_ref().clone()),
            &req,
            stream,
        ),
        Err(_) => Ok(HttpResponse::Unauthorized().body("Invalid or missing token")),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    database::init_db();

    let broadcaster = Broadcaster::new();

    println!("Server running at http://127.0.0.1:8080");
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(broadcaster.clone()))
            .route("/register", web::post().to(register_user))
            .route("/login", web::post().to(login_user))
            .route("/ws", web::get().to(ws_route))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
