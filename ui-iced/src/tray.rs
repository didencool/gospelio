use gospelio_core::Player;
use ksni::blocking::{Handle, TrayMethods};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;

use crate::stations::STATIONS;

/// Що трей може просити в основної програми
#[derive(Debug)]
pub enum TrayCommand {
    ShowSettings,
    Quit,
}

pub struct RadioTray {
    player: Arc<Player>,
    commands: Sender<TrayCommand>,
    pub playing: bool,
}

impl ksni::Tray for RadioTray {
    fn id(&self) -> String {
        "gospelio".into()
    }

    fn icon_name(&self) -> String {
        if self.playing {
            "gospelio-play-symbolic".into()
        } else {
            "gospelio-stop-symbolic".into()
        }
    }

    fn title(&self) -> String {
        "Gospelio".into()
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
        items.push(MenuItem::Separator);

        items.push(
            StandardItem {
                label: "Налаштування".into(),
                icon_name: "preferences-system".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.commands.send(TrayCommand::ShowSettings);
                }),
                ..Default::default()
            }
            .into(),
        );

        items.push(
            StandardItem {
                label: "Вихід".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.commands.send(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

/// Запускає трей у фоні. Повертає "ручку" трея та канал його команд.
pub fn start(player: Arc<Player>) -> (Handle<RadioTray>, Receiver<TrayCommand>) {
    let (tx, rx) = mpsc::channel();
    let tray = RadioTray { player, commands: tx, playing: false};
    let handle = tray
        .spawn()
        .expect("не вдалося запустити трей (чи є хост SNI, наприклад Waybar з модулем tray?)");
    (handle, rx)
}
