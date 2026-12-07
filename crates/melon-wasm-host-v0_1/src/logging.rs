use crate::melon;
use melon_wasm_host_common::{logging::log_tracing, state::PluginHostState};

impl melon::plugin::logging::Host for PluginHostState {
    fn log(
        &mut self,
        level: melon::plugin::logging::Level,
        message: String,
    ) -> wasmtime::Result<()> {
        match level {
            melon::plugin::logging::Level::Trace => tracing::trace!("[plugin] {message}"),
            melon::plugin::logging::Level::Debug => tracing::debug!("[plugin] {message}"),
            melon::plugin::logging::Level::Info => tracing::info!("[plugin] {message}"),
            melon::plugin::logging::Level::Warn => tracing::warn!("[plugin] {message}"),
            melon::plugin::logging::Level::Error => tracing::error!("[plugin] {message}"),
        }
        Ok(())
    }

    fn log_tracing(&mut self, event: Vec<u8>) -> wasmtime::Result<()> {
        log_tracing(&event);
        Ok(())
    }
}
