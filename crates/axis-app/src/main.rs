//! AXIS Browser - Main entry point
//!
//! This is the binary entry point for the AXIS Browser application.

use std::panic;
use tracing::{info, error, Level};
use tracing_subscriber::{fmt, EnvFilter};

use axis_ui::AxisApp;
use axis_core::BrowserBuilder;
use axis_servo::initialize_servo;
use axis_platform::initialize as platform_initialize;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    init_logging();

    // Set up panic hook for better error reporting
    setup_panic_hook();

    info!("Starting AXIS Browser v{}", env!("CARGO_PKG_VERSION"));

    // Initialize platform
    platform_initialize()?;

    // Initialize Servo engine
    initialize_servo()?;

    // Create and run application
    let app = AxisApp::new()?;

    info!("Application initialized, starting event loop");

    // Run the main event loop
    if let Err(e) = app.run().await {
        error!("Application error: {}", e);
        return Err(e.into());
    }

    info!("AXIS Browser shutdown complete");
    Ok(())
}

/// Initialize logging subsystem
fn init_logging() {
    // Use RUST_LOG env var or default to info
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,axis_browser=debug,axis_core=debug,axis_ui=debug,axis_servo=debug,axis_platform=debug"));

    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_file(true)
        .with_line_number(true)
        .init();
}

/// Set up panic hook for better crash reporting
fn setup_panic_hook() {
    panic::set_hook(Box::new(|panic_info| {
        let msg = match panic_info.payload().downcast_ref::<&str>() {
            Some(s) => *s,
            None => match panic_info.payload().downcast_ref::<String>() {
                Some(s) => s.as_str(),
                None => "Unknown panic",
            },
        };

        let location = panic_info.location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "Unknown location".to_string());

        error!(
            target: "panic",
            "PANIC at {}: {}",
            location, msg
        );

        // Print backtrace if available
        #[cfg(feature = "backtrace")]
        {
            use std::backtrace::Backtrace;
            error!(target: "panic", "\n{}", Backtrace::capture());
        }

        // Exit with error code
        std::process::exit(1);
    });
}

// Version info
const VERSION: &str = env!("CARGO_PKG_VERSION");
const GIT_HASH: Option<&str> = option_env!("GIT_HASH");
const BUILD_TIME: Option<&str> = option_env!("BUILD_TIME");

/// Print version information
fn print_version() {
    println!("AXIS Browser {}", VERSION);
    if let Some(hash) = GIT_HASH {
        println!("Git commit: {}", hash);
    }
    if let Some(time) = BUILD_TIME {
        println!("Build time: {}", time);
    }
    println!("Rust version: {}", env!("RUSTC_VERSION"));
}

/// Print help information
fn print_help() {
    print_version();
    println!();
    println!("Usage: axis-browser [OPTIONS] [URL]");
    println!();
    println!("Options:");
    println!("  -h, --help       Print this help message");
    println!("  -v, --version    Print version information");
    println!("  --private        Open in private/incognito mode");
    println!("  --new-window     Open in a new window");
    println!("  --config PATH    Use custom config file");
    println!("  --no-sandbox     Disable sandbox (for debugging)");
    println!();
    println!("Environment variables:");
    println!("  AXIS_CONFIG_DIR  Override config directory");
    println!("  AXIS_LOG_LEVEL   Override log level (trace, debug, info, warn, error)");
    println!("  RUST_LOG         Standard Rust log level");
}

/// Parse command line arguments
struct CliArgs {
    url: Option<String>,
    private: bool,
    new_window: bool,
    config_path: Option<std::path::PathBuf>,
    no_sandbox: bool,
    help: bool,
    version: bool,
}

impl CliArgs {
    fn parse() -> Self {
        let args: Vec<String> = std::env::args().collect();
        let mut cli = Self {
            url: None,
            private: false,
            new_window: false,
            config_path: None,
            no_sandbox: false,
            help: false,
            version: false,
        };

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "-h" | "--help" => cli.help = true,
                "-v" | "--version" => cli.version = true,
                "--private" => cli.private = true,
                "--new-window" => cli.new_window = true,
                "--config" => {
                    i += 1;
                    if i < args.len() {
                        cli.config_path = Some(std::path::PathBuf::from(&args[i]));
                    }
                }
                "--no-sandbox" => cli.no_sandbox = true,
                arg if !arg.starts_with('-') => {
                    cli.url = Some(arg.to_string());
                }
                _ => {
                    eprintln!("Unknown argument: {}", args[i]);
                    std::process::exit(1);
                }
            }
            i += 1;
        }

        cli
    }
}

/// Main entry with CLI argument parsing
fn main_with_args() -> anyhow::Result<()> {
    let cli = CliArgs::parse();

    if cli.help {
        print_help();
        return Ok(());
    }

    if cli.version {
        print_version();
        return Ok(());
    }

    // Set up logging based on CLI
    if let Ok(level) = std::env::var("AXIS_LOG_LEVEL") {
        std::env::set_var("RUST_LOG", level);
    }

    // Run the application
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;

    rt.block_on(main())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_args_parse() {
        let args = vec!["axis-browser".to_string(), "--help".to_string()];
        // Can't easily test without modifying env::args
    }

    #[test]
    fn test_version_constants() {
        assert!(!VERSION.is_empty());
    }
}