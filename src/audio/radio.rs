use std::{
    num::NonZeroUsize,
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use rodio::{Decoder, Source};

use stream_download::{
    Settings, StreamDownload,
    source::DecodeError,
    storage::{bounded::BoundedStorageProvider, memory::MemoryStorageProvider},
};

use tokio::runtime::Runtime;

pub const STATION_NAME: &str = "SomaFM - Drone Zone";

const STATION_URL: &str = "https://ice5.somafm.com/dronezone-128-mp3";

const BUFFER_SIZE: usize = 512 * 1024;
const PREFETCH_SIZE: u64 = 64 * 1024;

pub type RadioSource = Box<dyn Source + Send>;

pub type RadioResult = Result<RadioSource, String>;

// Radio Connection

pub fn connect(runtime: &Runtime) -> Receiver<RadioResult> {
    let (tx, rx) = mpsc::channel();

    let handle = runtime.handle().clone();

    thread::spawn(move || {
        let result = (|| -> RadioResult {
            let url = STATION_URL
                .parse()
                .map_err(|e| format!("Invalid URL: {e}"))?;

            let storage = BoundedStorageProvider::new(
                MemoryStorageProvider,
                NonZeroUsize::new(BUFFER_SIZE).unwrap(),
            );

            let settings = Settings::default()
                .prefetch_bytes(PREFETCH_SIZE)
                .retry_timeout(Duration::from_secs(5));

            // Establish HTTP connection
            let reader = handle.block_on(async {
                match tokio::time::timeout(
                    Duration::from_secs(15),
                    StreamDownload::new_http(url, storage, settings),
                )
                .await
                {
                    Ok(Ok(reader)) => Ok(reader),

                    Ok(Err(error)) => Err(error.decode_error().await.to_string()),

                    Err(_) => Err(String::from("Connection timed out")),
                }
            })?;

            // Initialize the streaming decoder.
            // This can wait for incoming audio bytes.
            let decoder = Decoder::builder()
                .with_data(reader)
                .with_hint("mp3")
                .with_seekable(false)
                .with_gapless(false)
                .build()
                .map_err(|e| e.to_string())?;

            Ok(Box::new(decoder))
        })();

        let _ = tx.send(result);
    });

    rx
}
