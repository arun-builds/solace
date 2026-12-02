use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use std::error::Error;
use std::fs::File;

pub struct AudioEngine {
    player: Player,
    _device: MixerDeviceSink,
}

impl AudioEngine {
    pub fn new(path: &str) -> Result<Self, Box<dyn Error>> {
        // Open the default audio output device
        let device = DeviceSinkBuilder::open_default_sink()?;

        // Create a player connected to the mixer
        let player = Player::connect_new(device.mixer());

        // Open the audio file
        let file = File::open(path)?;

        // Decode the audio
        let source = Decoder::try_from(file)?;

        // Set initial volume
        player.set_volume(0.35);

        // Queue the audio for infinite playback
        player.append(source.repeat_infinite());

        Ok(Self {
            player,
            _device: device,
        })
    }

    pub fn volume(&self) -> f32 {
        self.player.volume()
    }
}
