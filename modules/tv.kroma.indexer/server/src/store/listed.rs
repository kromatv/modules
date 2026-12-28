//! The list an admin picks a definition from, kept beside the definitions: each
//! visit would otherwise read and parse some 600 files.

use std::fs::{DirEntry, OpenOptions};
use std::time::SystemTime;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::{is_yml, DefinitionMeta, DefinitionStore};

const LISTED_FILE: &str = ".listed.json";

#[derive(Serialize, Deserialize)]
struct Listed {
    folder_changed_at: SystemTime,
    definitions: Vec<DefinitionMeta>,
}

impl DefinitionStore {
    /// List cached definitions (lightweight metadata), sorted by name. They are
    /// read again once a file was added to their folder, replaced or taken away.
    pub fn list(&self) -> Result<Vec<DefinitionMeta>> {
        let changed_at = self.folder_changed_at();
        match self.listed() {
            Some(listed) if Some(listed.folder_changed_at) == changed_at => Ok(listed.definitions),
            _ => self.list_again(),
        }
    }

    fn folder_changed_at(&self) -> Option<SystemTime> {
        std::fs::metadata(&self.dir).ok()?.modified().ok()
    }

    fn listed(&self) -> Option<Listed> {
        let written = std::fs::read(self.dir.join(LISTED_FILE)).ok()?;
        serde_json::from_slice(&written).ok()
    }

    // A new file dates its folder, so this one exists before the date is read.
    fn list_again(&self) -> Result<Vec<DefinitionMeta>> {
        let path = self.dir.join(LISTED_FILE);
        let _ = OpenOptions::new().create(true).append(true).open(&path);
        let Some(folder_changed_at) = self.folder_changed_at() else {
            return Ok(Vec::new());
        };
        let listed = Listed {
            folder_changed_at,
            definitions: self.read_definitions()?,
        };
        if let Ok(written) = serde_json::to_vec(&listed) {
            let _ = std::fs::write(path, written);
        }
        Ok(listed.definitions)
    }

    fn read_definitions(&self) -> Result<Vec<DefinitionMeta>> {
        let files = std::fs::read_dir(&self.dir)?.collect::<std::io::Result<Vec<_>>>()?;
        let mut definitions: Vec<_> = files
            .iter()
            .filter(|entry| is_yml(entry))
            .filter_map(definition_in)
            .collect();
        definitions.sort_by_key(|meta| meta.name.to_lowercase());
        Ok(definitions)
    }
}

// Keyed on the file stem, not the internal `id`: a definition's internal id can
// differ from its filename (`darkpeers-api.yml` -> `id: darkpeers`), and the stem
// is what `load` resolves.
fn definition_in(entry: &DirEntry) -> Option<DefinitionMeta> {
    let path = entry.path();
    let meta: DefinitionMeta = serde_yaml::from_slice(&std::fs::read(&path).ok()?).ok()?;
    Some(DefinitionMeta {
        id: path.file_stem()?.to_string_lossy().into_owned(),
        ..meta
    })
}

#[cfg(test)]
mod tests;
