use gst::prelude::*;
use gstreamer as gst;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

/// Події, які ядро надсилає в інтерфейс
#[derive(Debug, Clone)]
pub enum Event {
    Playing,
    Stopped,
    NowPlaying(String),
    Error(String),
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PLAYER_NAME: &str = "gospelio-player";

pub struct Player {
    playbin: gst::Element,
    running: Arc<AtomicBool>,
    events: Sender<Event>,
}

impl Player {
    /// Створює плеєр і канал, з якого UI читатиме події
    pub fn new() -> Result<(Player, Receiver<Event>)> {
        gst::init()?;

        let playbin = gst::ElementFactory::make("playbin")
            .name(PLAYER_NAME)
            .build()?;

        let bus = playbin.bus().expect("у playbin завжди є bus");
        let (tx, rx) = mpsc::channel();
        let running = Arc::new(AtomicBool::new(true));

        // Окремий потік слухає bus і перекладає повідомлення в наші події
        //uset running_for_thread = running.clone();
        let tx_for_thread = tx.clone();
        let running_for_thread = running.clone();
        thread::spawn(move || watch_bus(bus, tx_for_thread, running_for_thread));

        Ok((Player { playbin, running, events: tx }, rx))
    }

    pub fn play(&self, url: &str) -> Result<()> {
        self.playbin.set_state(gst::State::Null)?;
        self.playbin.set_property("uri", url);
        self.playbin.set_state(gst::State::Playing)?;
        Ok(())
    }

    pub fn stop(&self) -> Result<()> {
        self.playbin.set_state(gst::State::Null)?;
        let _ = self.events.send(Event::Stopped);
        Ok(())
    }

    /// 0.0 = тиша, 1.0 = нормальна гучність
    pub fn set_volume(&self, volume: f64) {
        self.playbin.set_property("volume", volume.clamp(0.0, 1.0));
    }
}

// Drop викликається автоматично, коли Player зникає зі scope
impl Drop for Player {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        let _ = self.playbin.set_state(gst::State::Null);
    }
}

fn watch_bus(bus: gst::Bus, tx: Sender<Event>, running: Arc<AtomicBool>) {
    use gst::MessageView;

    while running.load(Ordering::Relaxed) {
        // Чекаємо повідомлення не довше 200 мс, щоб могти перевірити прапорець running
        let Some(msg) = bus.timed_pop(gst::ClockTime::from_mseconds(200)) else {
            continue;
        };

        let event = match msg.view() {
            MessageView::Error(err) => Some(Event::Error(err.error().to_string())),
            MessageView::Eos(_) => Some(Event::Error("Потік завершився".into())),
            MessageView::Tag(tag) => tag
                .tags()
                .get::<gst::tags::Title>()
                .map(|t| Event::NowPlaying(t.get().to_string())),
            MessageView::StateChanged(sc) => {
                // Стани змінюють і внутрішні елементи, нам потрібен лише сам плеєр
                let from_player = msg
                    .src()
                    .map(|s| s.name().as_str() == PLAYER_NAME)
                    .unwrap_or(false);
                if !from_player {
                    None
                } else {
                    match sc.current() {
                        gst::State::Playing => Some(Event::Playing),
                        // gst::State::Null => Some(Event::Stopped),
                        _ => None,
                    }
                }
            }
            _ => None,
        };

        if let Some(event) = event {
            // Якщо отримувача більше немає, виходимо з потоку
            if tx.send(event).is_err() {
                break;
            }
        }
    }
}
