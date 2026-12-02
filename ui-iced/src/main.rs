mod stations;
mod tray;

use gospelio_core::{Event, Player};
use iced::widget::{button, column, row, slider, text};
use iced::{time, window, Element, Subscription, Task};
use ksni::blocking::Handle;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::Duration;

use stations::STATIONS;
use tray::{RadioTray, TrayCommand};

struct App {
    // Arc: плеєром володіють і вікноб і трей
    player: Arc<Player>,
    events: Receiver<Event>,
    tray_commands: Receiver<TrayCommand>,
    tray: Handle<RadioTray>,
    window: Option<window::Id>, // Some = Вікно відкрите, None = закрите
    status: String,
    now_playing: String,
    volume: f64,
}

#[derive(Debug, Clone)]
enum Message {
    Play(usize),
    Stop,
    VolumeChanged(f64),
    Tick,
    WindowOpened,
    WindowClosed(window::Id),
}

fn new() -> App {
    let (player, events) = Player::new().expect("не вдалося запустити GStreamer");
    let player = Arc::new(player);
    let (tray_handle, tray_commands) = tray::start(player.clone());

    App {
        player,
        events,
        tray_commands,
        tray: tray_handle,
        window: None,
        status: "Зупинено".into(),
        now_playing: String::new(),
        volume: 1.0,
    }
}

fn show_window(app: &mut App) -> Task<Message> {
    if let Some(id) = app.window {
        // Вікно вже є: пробуємо вивести його на передній план
        window::gain_focus(id)
    } else {
        let mut settings = window::Settings::default();
        settings.platform_specific.application_id = "gospelio".into();
        let (id, open) = window::open(settings);
        //let (id, open) = window::open(window::Settings::default());
        app.window = Some(id);
        open.map(|_| Message::WindowOpened)
    }
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Play(i) => {
            app.status = "Підключення...".into();
            app.now_playing.clear();
            if let Err(e) = app.player.play(STATIONS[i].url) {
                app.status = format!("Помилка: {e}");
            }
            Task::none()
        }
        Message::Stop => {
            let _ = app.player.stop();
            Task::none()
        }
        Message::VolumeChanged(v) => {
            app.volume = v;
            app.player.set_volume(v);
            Task::none()
        }
        Message::Tick => {
            while let Ok(event) = app.events.try_recv() {
                match event { 
                    Event::Playing => {
                        app.status = "▶ Грає".into();
                        app.tray.update(|tray: &mut RadioTray| tray.playing = true);
                    }
                    Event::Stopped => {
                        app.status = "■ Зупинено".into();
                        app.tray.update(|tray: &mut RadioTray| tray.playing = false);
                    }
                    Event::NowPlaying(title) => app.now_playing = title,
                    Event::Error(e) => {
                        app.status = format!("Помилка: {e}");
                        app.tray.update(|tray: &mut RadioTray| tray.playing = false);
                    }
                }
            }

            let mut tasks = Vec::new();
            while let Ok(command) = app.tray_commands.try_recv() {
                match command {
                    TrayCommand::ShowSettings => tasks.push(show_window(app)),
                    TrayCommand::Quit => tasks.push(iced::exit()),
                }
            }
            Task::batch(tasks)
        }
        Message::WindowOpened => Task::none(),
        Message::WindowClosed(id) => {
            if app.window == Some(id) {
                app.window = None;
            }
            Task::none()
        }
    }

}

// Тепер view знає, для якого вікна малює (плки вікно одне)
fn view(app: &App, _window: window::Id) -> Element<'_, Message> {
    let mut stations = column![].spacing(8);
    for (i, station) in STATIONS.iter().enumerate() {
        stations = stations.push(button(station.name).on_press(Message::Play(i)));
    }

    column![
        text("Налаштування").size(28),
        text("Тут з'являються налаштування."),
        text(app.status.as_str()).size(22),
        text(app.now_playing.as_str()),
        stations,
        button("Стоп").on_press(Message::Stop),
        row![
            text("Гучність"),
            slider(0.0..=1.0, app.volume, Message::VolumeChanged).step(0.01),
        ]
        .spacing(10),
    ]
    .spacing(15)
    .padding(20)
    .into()
}

fn title(_app: &App, _window: window::Id) -> String {
    "Gospelio - Налаштування".into()
}

fn subscription(_app: &App) -> Subscription<Message> {
    Subscription::batch(vec![
        time::every(Duration::from_millis(100)).map(|_| Message::Tick),
        window::close_events().map(Message::WindowClosed),
    ])
}

fn main() -> iced::Result {
    iced::daemon(new, update, view)
        .title(title)
        .subscription(subscription)
        .run()
}
