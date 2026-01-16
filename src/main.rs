use axum::{
    extract::State,
    response::Html,
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
use tokio::net::TcpListener;

// --- State Management ---
struct AppState {
    sys: Mutex<System>,
}

// --- API Response Structure ---
#[derive(Serialize)]
struct HostStats {
    cpu_usage: f32,      // Global CPU usage %
    memory_used: u64,    // Bytes
    memory_total: u64,   // Bytes
    uptime: u64,         // Seconds
    host_name: String,
    os_name: String,
}

#[tokio::main]
async fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();

    let shared_state = Arc::new(AppState {
        sys: Mutex::new(sys),
    });

    let app = Router::new()
        .route("/", get(index))
        .route("/api/stats", get(get_stats))
        .with_state(shared_state);

    let addr = "0.0.0.0:3000";
    println!("Monitor active on http://{}/ (Accessible via LAN IP)", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// --- Handlers ---

async fn index() -> Html<&'static str> {
    Html(include_str!("dashboard.html"))
}

async fn get_stats(State(state): State<Arc<AppState>>) -> Json<HostStats> {
    let mut sys = state.sys.lock().unwrap();

    sys.refresh_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );

    let global_cpu = sys.global_cpu_usage();
    let mem_used = sys.used_memory();
    let mem_total = sys.total_memory();
    let uptime = System::uptime();
    let host_name = System::host_name().unwrap_or_else(|| "Unknown".to_string());
    let os_name = System::name().unwrap_or_else(|| "Unknown OS".to_string());

    Json(HostStats {
        cpu_usage: global_cpu,
        memory_used: mem_used,
        memory_total: mem_total,
        uptime,
        host_name,
        os_name,
    })
}