use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use std::{
    error::Error,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    time::Duration,
};

pub struct AudioEngine {
    player: Player,
    device: MixerDeviceSink,

    tracks: Vec<PathBuf>,
    current_index: usize,

    duration: Option<Duration>,

    volume: f32,
    muted: bool,
}

impl AudioEngine {
    pub fn new(directory: &str) -> Result<Self, Box<dyn Error>> {
        let tracks = Self::discover_tracks(directory)?;

        if tracks.is_empty() {
            return Err(
                io::Error::new(io::ErrorKind::NotFound, "No supported audio files found").into(),
            );
        }

        let device = DeviceSinkBuilder::open_default_sink()?;

        let player = Player::connect_new(device.mixer());

        let mut engine = Self {
            player,
            device,

            tracks,
            current_index: 0,

            duration: None,

            volume: 0.35,
            muted: false,
        };

        engine.load_track(0)?;

        Ok(engine)
    }

    fn discover_tracks(directory: &str) -> io::Result<Vec<PathBuf>> {
        let mut tracks = Vec::new();

        for entry in fs::read_dir(directory)? {
            let entry = entry?;

            let path = entry.path();

            if path.is_file() && Self::is_supported(&path) {
                tracks.push(path);
            }
        }

        // Keep playlist ordering consistent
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

    fn load_track(&mut self, index: usize) -> Result<(), Box<dyn Error>> {
        let file = File::open(&self.tracks[index])?;

        let source = Decoder::try_from(file)?;

        let duration = source.total_duration();

        let was_paused = self.player.is_paused();

        // Create a new playback queue,
        // using the existing audio device.
        let player = Player::connect_new(self.device.mixer());

        player.set_volume(self.effective_volume());

        if was_paused {
            player.pause();
        }

        // Stop the previous playback
        self.player.stop();

        // Queue the new source
        player.append(source);

        // Replace the old player
        self.player = player;

        self.current_index = index;
        self.duration = duration;

        Ok(())
    }

    pub fn next_track(&mut self) -> Result<(), Box<dyn Error>> {
        let index = (self.current_index + 1) % self.tracks.len();

        self.load_track(index)
    }

    pub fn previous_track(&mut self) -> Result<(), Box<dyn Error>> {
        let index = (self.current_index + self.tracks.len() - 1) % self.tracks.len();

        self.load_track(index)
    }

    pub fn update(&mut self) -> Result<(), Box<dyn Error>> {
        if !self.player.is_paused() && self.player.empty() {
            self.next_track()?;
        }

        Ok(())
    }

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

    pub fn track_name(&self) -> String {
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
}
