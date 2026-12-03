use crate::config::AudioConfig;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use std::{
    error::Error,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    time::Duration,
};
mod radio;

use std::sync::mpsc::{Receiver, TryRecvError};

use tokio::runtime::Runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackMode {
    Local,
    Radio,
}

pub struct AudioEngine {
    // Music playback
    player: Player,
    tracks: Vec<PathBuf>,
    current_index: usize,
    duration: Option<Duration>,

    volume: f32,
    muted: bool,

    // Environmental audio
    ambient_player: Option<Player>,
    ambient_volume: f32,
    ambient_muted: bool,

    // Shared audio device
    device: MixerDeviceSink,

    mode: PlaybackMode,

    radio_connection: Option<Receiver<radio::RadioResult>>,

    radio_error: Option<String>,

    runtime: Runtime,
}

impl AudioEngine {
    pub fn new(config: &AudioConfig) -> Result<Self, Box<dyn Error>> {
        let tracks = Self::discover_tracks(&config.music_directory)?;

        if tracks.is_empty() {
            return Err(
                io::Error::new(io::ErrorKind::NotFound, "No supported audio files found").into(),
            );
        }

        let device = DeviceSinkBuilder::open_default_sink()?;

        let player = Player::connect_new(device.mixer());

        let mut engine = Self {
            // Music
            player,
            tracks,
            current_index: 0,
            duration: None,

            volume: config.volume,
            muted: config.muted,

            // Environmental audio
            ambient_player: None,
            ambient_volume: config.ambient_volume,
            ambient_muted: config.ambient_muted,

            device,

            // Internet radio
            mode: PlaybackMode::Local,
            radio_connection: None,
            radio_error: None,

            runtime: Runtime::new()?,
        };

        engine.load_track(0)?;

        Ok(engine)
    }

    // Discovery

    fn discover_tracks(directory: &str) -> io::Result<Vec<PathBuf>> {
        let mut tracks = Vec::new();

        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && Self::is_supported(&path) {
                tracks.push(path);
            }
        }

        tracks.sort();

        Ok(tracks)
    }

    fn is_supported(path: &Path) -> bool {
        let Some(extension) = path.extension() else {
            return false;
        };

        let extension = extension.to_string_lossy().to_lowercase();

        matches!(extension.as_str(), "mp3" | "wav" | "flac" | "ogg")
    }

    // Track Management

    fn load_track(&mut self, index: usize) -> Result<(), Box<dyn Error>> {
        let file = File::open(&self.tracks[index])?;
        let source = Decoder::try_from(file)?;

        let duration = source.total_duration();
        let was_paused = self.player.is_paused();

        let player = Player::connect_new(self.device.mixer());

        player.set_volume(self.effective_volume());

        if was_paused {
            player.pause();
        }

        self.player.stop();

        player.append(source);

        self.player = player;
        self.current_index = index;
        self.duration = duration;

        self.mode = PlaybackMode::Local;

        Ok(())
    }

    pub fn next_track(&mut self) -> Result<(), Box<dyn Error>> {
        if self.is_radio() {
            return Ok(());
        }

        let index = (self.current_index + 1) % self.tracks.len();

        self.load_track(index)
    }

    pub fn previous_track(&mut self) -> Result<(), Box<dyn Error>> {
        if self.is_radio() {
            return Ok(());
        }

        let index = (self.current_index + self.tracks.len() - 1) % self.tracks.len();

        self.load_track(index)
    }

    pub fn update(&mut self) -> Result<(), Box<dyn Error>> {
        // Check whether a connection has completed
        self.poll_radio_connection();

        if self.player.is_paused() || !self.player.empty() {
            return Ok(());
        }

        match self.mode {
            PlaybackMode::Local => {
                // Continue local playlist
                self.next_track()?;
            }

            PlaybackMode::Radio => {
                // Stream has ended.
                // Fall back to the local playlist.
                self.load_track(self.current_index)?;

                self.radio_error = Some(String::from("Radio disconnected"));
            }
        }

        Ok(())
    }

    // Music Playback

    pub fn toggle_pause(&self) {
        if self.player.is_paused() {
            self.player.play();
        } else {
            self.player.pause();
        }
    }

    pub fn is_paused(&self) -> bool {
        self.player.is_paused()
    }

    // Music Volume

    fn effective_volume(&self) -> f32 {
        if self.muted { 0.0 } else { self.volume }
    }

    fn apply_volume(&self) {
        self.player.set_volume(self.effective_volume());
    }

    pub fn increase_volume(&mut self) {
        self.volume = (self.volume + 0.05).clamp(0.0, 1.0);

        self.apply_volume();
    }

    pub fn decrease_volume(&mut self) {
        self.volume = (self.volume - 0.05).clamp(0.0, 1.0);

        self.apply_volume();
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;

        self.apply_volume();
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    // Environmental Audio

    pub fn set_ambient(&mut self, path: Option<&str>) -> Result<(), Box<dyn Error>> {
        let Some(path) = path else {
            self.ambient_player = None;
            return Ok(());
        };

        let file = File::open(path)?;
        let source = Decoder::try_from(file)?;

        let player = Player::connect_new(self.device.mixer());

        player.set_volume(self.effective_ambient_volume());

        // Drop the previous environmental player
        self.ambient_player = None;

        // Loop the new environmental sound
        player.append(source.repeat_infinite());

        self.ambient_player = Some(player);

        Ok(())
    }

    fn effective_ambient_volume(&self) -> f32 {
        if self.ambient_muted {
            0.0
        } else {
            self.ambient_volume
        }
    }

    fn apply_ambient_volume(&self) {
        if let Some(player) = &self.ambient_player {
            player.set_volume(self.effective_ambient_volume());
        }
    }

    pub fn increase_ambient_volume(&mut self) {
        self.ambient_volume = (self.ambient_volume + 0.05).clamp(0.0, 1.0);

        self.apply_ambient_volume();
    }

    pub fn decrease_ambient_volume(&mut self) {
        self.ambient_volume = (self.ambient_volume - 0.05).clamp(0.0, 1.0);

        self.apply_ambient_volume();
    }

    pub fn toggle_ambient_mute(&mut self) {
        self.ambient_muted = !self.ambient_muted;

        self.apply_ambient_volume();
    }

    pub fn ambient_volume(&self) -> f32 {
        self.ambient_volume
    }

    pub fn is_ambient_muted(&self) -> bool {
        self.ambient_muted
    }

    pub fn has_ambient(&self) -> bool {
        self.ambient_player.is_some()
    }

    // Track Information

    pub fn track_name(&self) -> String {
        if self.is_radio() {
            return radio::STATION_NAME.to_string();
        }

        self.tracks[self.current_index]
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| String::from("Unknown track"))
    }

    pub fn track_number(&self) -> usize {
        self.current_index + 1
    }

    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }

    pub fn position(&self) -> Duration {
        self.player.get_pos()
    }

    pub fn duration(&self) -> Option<Duration> {
        self.duration
    }

    // Internet Radio

    pub fn toggle_radio(&mut self) -> Result<(), Box<dyn Error>> {
        self.radio_error = None;

        if self.radio_connection.is_some() {
            // Cancel interest in a pending connection.
            self.radio_connection = None;
            return Ok(());
        }

        match self.mode {
            PlaybackMode::Local => {
                self.connect_radio();
            }

            PlaybackMode::Radio => {
                self.load_track(self.current_index)?;
            }
        }

        Ok(())
    }

    fn connect_radio(&mut self) {
        self.radio_error = None;

        self.radio_connection = Some(radio::connect(&self.runtime));
    }

    fn poll_radio_connection(&mut self) {
        let result = match &self.radio_connection {
            Some(receiver) => receiver.try_recv(),
            None => return,
        };

        match result {
            Ok(Ok(source)) => {
                self.radio_connection = None;

                let was_paused = self.player.is_paused();

                let player = Player::connect_new(self.device.mixer());

                player.set_volume(self.effective_volume());

                if was_paused {
                    player.pause();
                }

                self.player.stop();

                player.append(source);

                self.player = player;

                self.duration = None;

                self.mode = PlaybackMode::Radio;
            }

            Ok(Err(error)) => {
                self.radio_connection = None;

                self.radio_error = Some(error);
            }

            Err(TryRecvError::Empty) => {
                // Still connecting.
                // Continue running the application.
            }

            Err(TryRecvError::Disconnected) => {
                self.radio_connection = None;

                self.radio_error = Some(String::from("Radio connection worker disconnected"));
            }
        }
    }

    pub fn is_radio(&self) -> bool {
        self.mode == PlaybackMode::Radio
    }

    pub fn is_connecting(&self) -> bool {
        self.radio_connection.is_some()
    }

    pub fn radio_error(&self) -> Option<&str> {
        self.radio_error.as_deref()
    }
}
