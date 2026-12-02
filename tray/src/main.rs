use gospelio_core::{Event, Player};
use ksni::blocking::TrayMethods;

struct Station {
    name: &'static str,
    url: &'static str,
}

// ТИмчасово дублюємо список із ui-iced; Пізніше внесемо в gospelio_core
const STATIONS: [Station; 2] = [
    Station {name: "JT Radio 192Кбс: Християнське радіо", url: "http://ua.jtradio.net/live192"},
    Station {name: "JT Radio 48Кбс: Християнське радіо", url: "http://ua.jtradio.net/live48"},
];

// Усе, що "знає" іконка в треї
struct RadioTray {
    player: Player,
    status: String,
}

impl ksni::Tray for RadioTray {
    fn id(&self) -> String {
        "gospelio".into()
    }

    fn icon_name(&self) -> String {
        "multimedia-player".into()
    }

    fn title(&self) -> String {
        self.status.clone()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;

        let mut items: Vec<ksni::MenuItem<Self>> = Vec::new();
        
        for station in STATIONS.iter() {
            let url = station.url;
            items.push(
                StandardItem {
                    label: station.name.into(),
                    icon_name: "media-playback-start".into(),
                    activate: Box::new(move |this: &mut Self| {
                        let _ = this.player.play(url);
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }
        
        items.push(MenuItem::Separator);

        items.push(
            StandardItem {
                label: "Стоп".into(),
                icon_name: "media-playback-stop".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.player.stop();
                }),
                ..Default::default()
            }
            .into(),
        );

        items.push(
            StandardItem {
                label: "Вихід".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

fn main() {
    let (player, events) = Player::new().expect("не вдалося запустити GStreamer");
    
    let tray = RadioTray {
        player,
        status: "Gospelio".into(),
    };

    let handle = tray
        .spawn()
        .expect("не вдалося запустити трей (чи є хост SNI, наприклад Waybar з модулем tray?)");
    // Переносимо події ядра в заголовок трея 
    for event in events {
        let text = match event {
            Event::Playing => "▶ Грає".to_string(),
            Event::Stopped => "■ Зупинено".to_string(),
            Event::NowPlaying(title) => format!("♪ {title}"),
            Event::Error(e) => format!("Помилка: {e}"),
        };
        handle.update(|tray: &mut RadioTray| tray.status = text);
    }
} 

