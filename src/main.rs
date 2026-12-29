use std::{error::Error, path::PathBuf};
use traycore::{Config, Plugin};

const PLUGINS: &[Plugin] = &[];
const HELP: &str = "Usage:
  traycore [--config FILE]
  traycore status [NAME|all]
  traycore start|stop|restart NAME|all

Changes apply to this session only.";

fn config_path() -> Result<PathBuf, Box<dyn Error>> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::home_dir().map(|p| p.join(".config")))
        .ok_or("Cannot locate configuration directory")?;
    Ok(base.join("traycore/config.toml"))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let path = match args.as_slice() {
        [] => config_path()?,
        [arg, path] if arg == "--config" => PathBuf::from(path),
        [arg] if arg == "--help" || arg == "-h" || arg == "help" => {
            println!("{HELP}");
            return Ok(());
        }
        [arg] if arg == "status" => return traycore::command("status", "all").await,
        [action, name]
            if matches!(
                action.to_str(),
                Some("status" | "start" | "stop" | "restart")
            ) =>
        {
            return traycore::command(action.to_str().ok_or(HELP)?, name.to_str().ok_or(HELP)?)
                .await;
        }
        _ => return Err(HELP.into()),
    };
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let config: Config = toml::from_str(&text)?;
    config.run(PLUGINS).await
}
