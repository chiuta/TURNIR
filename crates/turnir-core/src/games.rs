//! Profile pentru jocuri existente: doar parametri de format (mărimea echipei,
//! „cel mai bun din”, egaluri). Numele jocurilor sunt folosite strict descriptiv;
//! mărcile aparțin deținătorilor lor. TURNIR nu conține și nu accesează niciun
//! cod, asset sau API al acestor jocuri.

pub struct GameProfile {
    pub key: &'static str,
    pub name: &'static str,
    pub team_size: u32,
    pub best_of: Option<u32>,
    pub draws: bool,
}

pub const GAMES: &[GameProfile] = &[
    GameProfile {
        key: "cs2",
        name: "Counter-Strike 2",
        team_size: 5,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "dota2",
        name: "Dota 2",
        team_size: 5,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "lol",
        name: "League of Legends",
        team_size: 5,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "valorant",
        name: "Valorant",
        team_size: 5,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "rocket-league",
        name: "Rocket League",
        team_size: 3,
        best_of: Some(5),
        draws: false,
    },
    GameProfile {
        key: "overwatch2",
        name: "Overwatch 2",
        team_size: 5,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "sc2",
        name: "StarCraft II",
        team_size: 1,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "sf6",
        name: "Street Fighter 6",
        team_size: 1,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "tekken8",
        name: "Tekken 8",
        team_size: 1,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "eafc",
        name: "EA Sports FC",
        team_size: 1,
        best_of: None,
        draws: true,
    },
    GameProfile {
        key: "efootball",
        name: "eFootball",
        team_size: 1,
        best_of: None,
        draws: true,
    },
    GameProfile {
        key: "sah",
        name: "Șah online",
        team_size: 1,
        best_of: None,
        draws: true,
    },
    GameProfile {
        key: "duel",
        name: "DUEL",
        team_size: 1,
        best_of: Some(3),
        draws: false,
    },
    GameProfile {
        key: "generic",
        name: "Joc generic",
        team_size: 1,
        best_of: Some(1),
        draws: false,
    },
];

pub fn find(key: &str) -> Option<&'static GameProfile> {
    GAMES.iter().find(|g| g.key.eq_ignore_ascii_case(key))
}
