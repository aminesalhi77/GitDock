pub mod config;
pub mod desktop;
pub mod discover;
pub mod error;
pub mod git;
pub mod github;
pub mod hash;
pub mod host;
pub mod index;
pub mod launch;
pub mod paths;
pub mod plan;
pub mod platform;
pub mod rank;
pub mod run_plan;
pub mod scan;
pub mod service;
pub mod store;
pub mod time;
pub mod tool;
pub mod watch;

pub use config::AppConfig;
pub use error::{Error, Result};
pub use host::HostProfile;
pub use index::ToolIndex;
pub use plan::{LaunchPlan, RepoFacts};
pub use rank::{classify_repo, rank_tools, tokenize};
pub use scan::{scan, ScanOptions, ScanProgress};
pub use service::{AppState, ScanStatus};
pub use store::{ScanRecord, Store, SCHEMA_VERSION};
pub use tool::{
    detect_runtime, mark_duplicates, Citation, HostNeed, LaunchMode, RunIntent, Runtime, Tool,
    ToolKind,
};
