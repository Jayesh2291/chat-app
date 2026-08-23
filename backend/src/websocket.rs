use actix::{Actor, ActorContext, Addr, AsyncContext, Handler, Message as ActixMessage, StreamHandler};
use actix_web_actors::ws;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Broadcaster {
    sessions: Arc<Mutex<Vec<Addr<MyWebSocket>>>>,
}

impl Broadcaster {
    pub fn new() -> Self {
        Broadcaster {
            sessions: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn register(&self, addr: Addr<MyWebSocket>) {
        self.sessions.lock().unwrap().push(addr);
    }

    fn unregister(&self, addr: &Addr<MyWebSocket>) {
        self.sessions.lock().unwrap().retain(|a| a != addr);
    }

    fn broadcast(&self, text: String) {
        for addr in self.sessions.lock().unwrap().iter() {
            addr.do_send(ChatMessage(text.clone()));
        }
    }
}

#[derive(ActixMessage)]
#[rtype(result = "()")]
pub struct ChatMessage(pub String);

#[derive(Serialize, Deserialize)]
struct Envelope {
    username: String,
    message: String,
}

pub struct MyWebSocket {
    username: String,
    last_heartbeat: Instant,
    broadcaster: Broadcaster,
}

impl MyWebSocket {
    pub fn new(username: String, broadcaster: Broadcaster) -> Self {
        MyWebSocket {
            username,
            last_heartbeat: Instant::now(),
            broadcaster,
        }
    }
}

impl Actor for MyWebSocket {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.last_heartbeat = Instant::now();
        self.broadcaster.register(ctx.address());

        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if Instant::now().duration_since(act.last_heartbeat) > CLIENT_TIMEOUT {
                ctx.stop();
            } else {
                ctx.ping(b"");
            }
        });
    }

    fn stopped(&mut self, ctx: &mut Self::Context) {
        self.broadcaster.unregister(&ctx.address());
    }
}

impl Handler<ChatMessage> for MyWebSocket {
    type Result = ();

    fn handle(&mut self, msg: ChatMessage, ctx: &mut Self::Context) {
        ctx.text(msg.0);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for MyWebSocket {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                let envelope = Envelope {
                    username: self.username.clone(),
                    message: text.to_string(),
                };
                if let Ok(payload) = serde_json::to_string(&envelope) {
                    self.broadcaster.broadcast(payload);
                }
            }
            Ok(ws::Message::Ping(msg)) => {
                self.last_heartbeat = Instant::now();
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.last_heartbeat = Instant::now();
            }
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => (),
        }
    }
}
