//! # pendulum-app
//!
//! N중진자 실시간 시각화 웹 서버.
//!
//! axum HTTP 서버가 정적 HTML을 서빙하고, WebSocket으로
//! 물리 시뮬레이션 프레임 데이터를 브라우저에 전송한다.
//!
//! ```bash
//! cargo run -p pendulum-app
//! # → http://localhost:8080
//! ```

mod logger;

use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::Html,
    routing::get,
};
use futures::{SinkExt, StreamExt};
use pendulum_physics::{PendulumSystem, State, positions};
use pendulum_physics::integrator::step;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone, Serialize)]
struct FrameData {
    positions: Vec<(f64, f64)>,
    sim_time: f64,
    running: bool,
}

#[derive(Deserialize)]
#[serde(tag = "cmd")]
enum ClientMsg {
    #[serde(rename = "start")]
    Start { n: usize, lengths: Vec<f64>, masses: Vec<f64>, angles: Vec<f64> },
    #[serde(rename = "pause")]
    Pause,
    #[serde(rename = "resume")]
    Resume,
    #[serde(rename = "reset")]
    Reset,
}

struct SimState {
    system: Option<PendulumSystem>,
    state: Option<State>,
    running: bool,
    sim_time: f64,
    logger: Option<logger::Logger>,
}

#[tokio::main]
async fn main() {
    let sim = Arc::new(Mutex::new(SimState {
        system: None,
        state: None,
        running: false,
        sim_time: 0.0,
        logger: None,
    }));

    let app = Router::new()
        .route("/", get(index_handler))
        .route("/ws", get({
            let sim = sim.clone();
            move |ws| ws_handler(ws, sim)
        }));

    let addr = "0.0.0.0:8080";
    println!("🔗 http://localhost:8080");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn index_handler() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn ws_handler(ws: WebSocketUpgrade, sim: Arc<Mutex<SimState>>) -> axum::response::Response {
    ws.on_upgrade(move |socket| handle_socket(socket, sim))
}

async fn handle_socket(socket: WebSocket, sim: Arc<Mutex<SimState>>) {
    let (mut sender, mut receiver) = socket.split();

    // Spawn physics loop
    let sim_clone = sim.clone();
    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(60);

    // Physics tick task
    let physics_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(16));
        loop {
            interval.tick().await;
            let frame = {
                let mut s = sim_clone.lock().await;
                if s.running {
                    if let (Some(system), Some(state)) = (&s.system, &s.state) {
                        let system_clone = system.clone();
                        let mut new_state = state.clone();
                        for _ in 0..16 {
                            new_state = step(&system_clone, &new_state, 0.001);
                            s.sim_time += 0.001;
                            if new_state.theta.iter().any(|v| !v.is_finite()) {
                                s.running = false;
                                break;
                            }
                        }
                        let pts = positions(&system_clone, &new_state);
                        if let Some(logger) = &mut s.logger {
                            logger.record(&pts);
                        }
                        s.state = Some(new_state);
                        Some(FrameData { positions: pts, sim_time: s.sim_time, running: true })
                    } else { None }
                } else if let (Some(system), Some(state)) = (&s.system, &s.state) {
                    let pts = positions(system, state);
                    Some(FrameData { positions: pts, sim_time: s.sim_time, running: false })
                } else {
                    Some(FrameData { positions: vec![], sim_time: 0.0, running: false })
                }
            };
            if let Some(frame) = frame {
                let json = serde_json::to_string(&frame).unwrap();
                if tx.send(json).await.is_err() { break; }
            }
        }
    });

    // Send frames to client
    let send_handle = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() { break; }
        }
    });

    // Receive client messages
    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(text) = msg {
            if let Ok(cmd) = serde_json::from_str::<ClientMsg>(&text) {
                let mut s = sim.lock().await;
                match cmd {
                    ClientMsg::Start { n, lengths, masses, angles } => {
                        let system = PendulumSystem::new(
                            lengths[..n].to_vec(),
                            masses[..n].to_vec(),
                        );
                        let theta: Vec<f64> = angles[..n].iter().map(|a| a.to_radians()).collect();
                        let state = State { theta, omega: vec![0.0; n] };
                        s.system = Some(system);
                        s.state = Some(state);
                        s.sim_time = 0.0;
                        s.running = true;
                        s.logger = logger::Logger::new().ok();
                    }
                    ClientMsg::Pause => { s.running = false; }
                    ClientMsg::Resume => { s.running = true; }
                    ClientMsg::Reset => {
                        if let Some(logger) = s.logger.take() {
                            let _ = logger.flush();
                        }
                        s.system = None;
                        s.state = None;
                        s.running = false;
                        s.sim_time = 0.0;
                    }
                }
            }
        }
    }

    physics_handle.abort();
    send_handle.abort();
}
