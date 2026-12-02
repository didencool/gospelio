pub struct Station {
    pub name: &'static str,
    pub url: &'static str,
}

pub const STATIONS: [Station; 2] = [
    Station {name: "JT Radio 192Кбс: Християнське радіо", url: "http://ua.jtradio.net/live192"},
    Station {name: "JT Radio 48Кбс: Християнське радіо", url: "http://ua.jtradio.net/live48"},
];
