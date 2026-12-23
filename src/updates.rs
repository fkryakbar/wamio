//! Retain the upstream update types for syncs, but never install ZapFast
//! releases into a Wamio installation.

pub use fastframe_update::{
    CHECK_INTERVAL, DownloadState, Installation, Kind, Prepared, Release, Source, Unsupported,
    Updater,
};

pub const ENABLED: bool = false;

pub fn updater() -> anyhow::Result<Updater> {
    anyhow::bail!("Wamio is updated by rebuilding the fork")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_upstream_updater_is_unavailable() {
        assert!(super::updater().is_err());
    }
}
