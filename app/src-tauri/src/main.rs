// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `TurboSpice mcp …` is the bundled CLI's MCP server. AI assistants run it
    // this way where the CLI's own path doesn't last: an AppImage mounts
    // itself somewhere new each launch, so they run the AppImage itself.
    if std::env::args_os().nth(1).is_some_and(|a| a == "mcp") {
        std::process::exit(turbo_spice_app_lib::mcp_clients::run_cli(
            std::env::args_os().skip(1),
        ));
    }
    turbo_spice_app_lib::run()
}
