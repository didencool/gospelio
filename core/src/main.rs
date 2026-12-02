use gospelio_core::{Event, Player};

fn main() -> gospelio_core::Result<()> {
    let url = std::env::args()
        .nth(1)
        .ok_or("Використання: cargo run -p gospelio-core -- <URL потоку>")?;

    let (player, events) = Player::new()?;
    player.play(&url)?;

    // recv() блокується, поки не прийде подія
    for event in events {
        match event {
            Event::Playing => println!("▶ Грає"),
            Event::Stopped => println!("■ Зупинено"),
            Event::NowPlaying(title) => println!("♪ {title}"),
            Event::Error(e) => {
                eprintln!("Помилка: {e}");
                break;
            }
        }
    }
    Ok(())
}
