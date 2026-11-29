use anyhow::{Result, bail};

use crate::cmd::{Remove, Run};
use crate::db;
use crate::util;

impl Run for Remove {
    fn run(&self) -> Result<()> {
        db::with(|db| {
            for path in &self.paths {
                if !db.remove(path) {
                    let path_abs = util::resolve_path(path)?;
                    let path_abs = util::path_to_str(&path_abs)?;
                    if path_abs == path || !db.remove(path_abs) {
                        bail!("path not found in database: {path}")
                    }
                }
            }
            Ok(())
        })
    }
}
