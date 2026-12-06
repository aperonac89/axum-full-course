use axum::extract::FromRef;
use std::collections::HashMap;
use std::sync::{Arc, atomic::AtomicU64};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct Config {
    pub app_name: &'static str,
    pub max_todos: u32,
}

#[derive(Clone)]
pub struct AppState {
    pub counter: Arc<std::sync::Mutex<u64>>,
    pub todos: DbState,
    pub config: Config,
    pub greeter: Arc<dyn Greeter>,
    pub hits: Arc<AtomicU64>,
    pub clock: Arc<dyn Clock>,
    pub journal: Arc<tokio::sync::Mutex<Vec<String>>>,
    pub greeters: Arc<HashMap<&'static str, Arc<dyn Greeter>>>,
    pub users: Arc<UserDirectory>,
}

// Exercise 2
#[derive(Clone)]
pub struct DbState {
    pub todos: Arc<RwLock<HashMap<u32, String>>>,
}

impl FromRef<AppState> for DbState {
    fn from_ref(state: &AppState) -> Self {
        state.todos.clone()
    }
}
// End of Exercise 2
pub trait Greeter: Send + Sync {
    fn greet(&self, name: &str) -> String;
}

struct EnglishGreeter;
struct HindiGreeter;
struct SpanishGreeter;

impl Greeter for EnglishGreeter {
    fn greet(&self, name: &str) -> String {
        format!("Hello, {name}")
    }
}

impl Greeter for HindiGreeter {
    fn greet(&self, name: &str) -> String {
        format!("Namaste, {name}")
    }
}

impl Greeter for SpanishGreeter {
    fn greet(&self, name: &str) -> String {
        format!("Hola, {name}")
    }
}

pub fn production_state() -> AppState {
    let mut greeters: HashMap<&'static str, Arc<dyn Greeter>> = HashMap::new();
    greeters.insert("en", Arc::new(EnglishGreeter));
    greeters.insert("hi", Arc::new(HindiGreeter));
    greeters.insert("es", Arc::new(SpanishGreeter));

    AppState {
        counter: Arc::new(std::sync::Mutex::new(0u64)),
        todos: DbState {
            todos: Arc::new(RwLock::new(HashMap::from([
                (1, "read the module".to_string()),
                (2, "un the curl commands".to_string()),
            ]))),
        },
        config: Config {
            app_name: "axum-course",
            max_todos: 3,
        },
        greeter: Arc::new(EnglishGreeter),
        hits: Arc::new(AtomicU64::new(0)),
        clock: Arc::new(SystemClock),
        journal: Arc::new(tokio::sync::Mutex::new(Vec::new())),
        greeters: Arc::new(greeters),
        users: Arc::new(UserDirectory::demo()),
    }
}

pub trait Clock: Send + Sync {
    fn now_epoch(&self) -> u64;
}

struct SystemClock;

impl Clock for SystemClock {
    fn now_epoch(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

// Lesson 8
pub struct UserDirectory {
    pub roles: HashMap<&'static str, &'static str>,
}

impl UserDirectory {
    pub fn demo() -> Self {
        Self {
            roles: HashMap::from([("asha", "admin"), ("ravi", "reader")]),
        }
    }
}
