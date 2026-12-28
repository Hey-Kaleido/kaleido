//! The default output of the computer, open only while something sounds.
use crate::ports::{Refusal, Speaker};
use rodio::{DeviceSinkBuilder, Player, buffer::SamplesBuffer};
use std::{num::{NonZeroU16, NonZeroU32}, sync::{Arc, Mutex}};

/// One voice at a time.
#[derive(Default)]
pub struct Speakers(Mutex<Option<Arc<Player>>>);

impl Speakers {
    fn swap(&self, player: Option<Arc<Player>>) -> Option<Arc<Player>> {
        std::mem::replace(&mut *self.0.lock().unwrap_or_else(|broken| broken.into_inner()), player)
    }
}

impl Speaker for Speakers {
    fn play(&self, samples: Vec<f32>, rate: u32) -> Result<(), Refusal> {
        let mut output = DeviceSinkBuilder::open_default_sink().map_err(|_| Refusal::Failed)?;
        output.log_on_drop(false);
        let player = Arc::new(Player::connect_new(output.mixer()));
        player.append(SamplesBuffer::new(NonZeroU16::MIN, NonZeroU32::new(rate).ok_or(Refusal::Failed)?, samples));
        if let Some(before) = self.swap(Some(player.clone())) {
            before.stop();
        }
        player.sleep_until_end();
        Ok(())
    }
    fn stop(&self) {
        if let Some(player) = self.swap(None) {
            player.stop();
        }
    }
}
