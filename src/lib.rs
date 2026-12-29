pub mod engine;
use engine::Running;
pub use ksni;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    pin::Pin,
};
use zbus::{Connection, fdo};

const SERVICE: &str = "org.traycore.Host";
const PATH: &str = "/org/traycore/Host";
const INTERFACE: &str = "org.traycore.Control";

pub type Start = Pin<Box<dyn Future<Output = Result<Running, String>> + Send>>;

pub struct Plugin {
    pub name: &'static str,
    pub start: fn(Connection, toml::Table) -> Start,
}

#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    enabled: bool,
    #[serde(flatten)]
    options: toml::Table,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    plugins: BTreeMap<String, Settings>,
}

impl Config {
    fn validate(&self, registry: &[Plugin]) -> Result<(), String> {
        let mut names = BTreeSet::new();
        for plugin in registry {
            let name = plugin.name;
            if name.trim().is_empty() || name == "all" || !names.insert(name) {
                return Err(format!("Invalid or duplicate plugin name: {name}"));
            }
        }
        for name in self.plugins.keys() {
            if !names.contains(name.as_str()) {
                return Err(format!("Unknown plugin: {name}"));
            }
        }
        Ok(())
    }

    pub async fn run(self, registry: &'static [Plugin]) -> Result<(), Box<dyn Error>> {
        self.validate(registry)?;
        let bus = Connection::session().await?;
        let host = Host {
            registry,
            settings: self,
            running: BTreeMap::new(),
        };
        bus.object_server().at(PATH, host).await?;
        let interface = bus.object_server().interface::<_, Host>(PATH).await?;
        {
            let mut host = interface.get_mut().await;
            bus.request_name(SERVICE).await?;
            for plugin in registry {
                if host
                    .settings
                    .plugins
                    .get(plugin.name)
                    .is_some_and(|s| s.enabled)
                {
                    host.apply(&bus, "start", plugin.name).await?;
                }
            }
        }
        std::future::pending().await
    }
}

struct Host {
    registry: &'static [Plugin],
    settings: Config,
    running: BTreeMap<&'static str, Running>,
}

impl Host {
    async fn apply(&mut self, bus: &Connection, action: &str, target: &str) -> fdo::Result<String> {
        if !matches!(action, "start" | "stop" | "restart" | "status") {
            return Err(fdo::Error::InvalidArgs("Unknown action".into()));
        }
        self.running.retain(|_, job| job.active());
        let mut lines = Vec::new();
        for plugin in self
            .registry
            .iter()
            .filter(|p| target == "all" || p.name == target)
        {
            let name = plugin.name;
            if matches!(action, "stop" | "restart")
                && let Some(job) = self.running.remove(name)
            {
                job.stop().await;
            }
            if matches!(action, "start" | "restart") && !self.running.contains_key(name) {
                let options = self
                    .settings
                    .plugins
                    .get(name)
                    .map(|s| s.options.clone())
                    .unwrap_or_default();
                let job = (plugin.start)(bus.clone(), options)
                    .await
                    .map_err(|e| fdo::Error::Failed(format!("{name}: {e}")))?;
                self.running.insert(name, job);
            }
            let state = if self.running.contains_key(name) {
                "running"
            } else {
                "stopped"
            };
            lines.push(format!("{name}: {state}"));
        }
        if lines.is_empty() {
            if target == "all" {
                return Ok("No plugins registered.".into());
            }
            return Err(fdo::Error::InvalidArgs(format!("Unknown plugin: {target}")));
        }
        Ok(lines.join("\n"))
    }
}

#[zbus::interface(name = "org.traycore.Control")]
impl Host {
    async fn control(
        &mut self,
        action: &str,
        target: &str,
        #[zbus(connection)] bus: &Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> fdo::Result<String> {
        let sender = header
            .sender()
            .ok_or_else(|| fdo::Error::AccessDenied("Missing sender".into()))?;
        let uid = fdo::DBusProxy::new(bus)
            .await?
            .get_connection_unix_user(sender.clone().into())
            .await?;
        if uid != unsafe { libc::geteuid() } {
            return Err(fdo::Error::AccessDenied("Wrong user".into()));
        }
        self.apply(bus, action, target).await
    }
}

pub async fn command(action: &str, target: &str) -> Result<(), Box<dyn Error>> {
    let bus = Connection::session().await?;
    let reply = bus
        .call_method(
            Some(SERVICE),
            PATH,
            Some(INTERFACE),
            "Control",
            &(action, target),
        )
        .await?;
    println!("{}", reply.body().deserialize::<String>()?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_config_is_valid() {
        let cfg: Config = toml::from_str(include_str!("../config.toml")).unwrap();
        assert!(cfg.validate(&[]).is_ok());
    }
    #[test]
    fn reject_unknown_plugins() {
        let cfg: Config = toml::from_str("[plugins.unknown]\nenabled=true").unwrap();
        assert!(cfg.validate(&[]).is_err());
    }
    #[test]
    fn options_are_separate_from_startup_policy() {
        let cfg: Config = toml::from_str("[plugins.test]\nsize=24").unwrap();
        let settings = &cfg.plugins["test"];
        assert!(!settings.enabled);
        assert_eq!(settings.options["size"].as_integer(), Some(24));
    }
}
