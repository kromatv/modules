//! The downloads paused along with the engine, kept on disk: the server that
//! lets them go on is often not the one that paused them.

use std::path::Path;

const FILE: &str = "paused-with-engine.json";

pub(super) fn held(state_dir: &Path) -> Vec<String> {
    std::fs::read(state_dir.join(FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub(super) fn hold(state_dir: &Path, ids: &[String]) {
    let mut all = held(state_dir);
    all.retain(|id| !ids.contains(id));
    all.extend_from_slice(ids);
    let written = serde_json::to_vec(&all)
        .map_err(std::io::Error::other)
        .and_then(|bytes| std::fs::write(state_dir.join(FILE), bytes));
    if let Err(error) = written {
        tracing::warn!(%error, "could not keep which downloads were paused; they stay paused");
    }
}

pub(super) fn release(state_dir: &Path) {
    std::fs::remove_file(state_dir.join(FILE)).ok();
}
