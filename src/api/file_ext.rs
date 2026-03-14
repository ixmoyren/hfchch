use crate::api::ApiError;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::task::spawn_blocking;

pub(crate) struct FileLock {
    inner: Arc<File>,
}

impl FileLock {
    pub async fn lock_file(mut path: PathBuf) -> Result<FileLock, ApiError> {
        path.set_extension("lock");

        let file = spawn_blocking(move || {
            let open_option = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(true)
                .open(path);
            match open_option {
                Ok(file) => match file.lock() {
                    Ok(_) => Ok::<File, io::Error>(file),
                    Err(error) => Err(error),
                },
                Err(error) => Err(error),
            }
        })
        .await??;

        Ok(Self {
            inner: Arc::new(file),
        })
    }

    pub async fn unlock(&self) -> Result<(), ApiError> {
        let file = self.inner.clone();
        spawn_blocking(move || {
            if let Err(error) = file.unlock() {
                Err(error)
            } else {
                Ok::<(), io::Error>(())
            }
        })
        .await??;
        Ok(())
    }
}
