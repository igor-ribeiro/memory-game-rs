//! Everything the game says, in each language. A text missing from one of them doesn't compile.
//!
//! `use_text()` in a component gives the texts, and draws it again when the language changes.

use web_sys::window;
use yew::prelude::*;

use crate::online::Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Pt,
    En,
}

impl Lang {
    /// What the browser asks for: "pt-BR" and "pt" are Portuguese, all others English.
    pub fn of_browser() -> Self {
        let tag = window().and_then(|window| window.navigator().language());
        Self::from_tag(&tag.unwrap_or_default())
    }

    fn from_tag(tag: &str) -> Self {
        match tag.split(['-', '_']).next() {
            Some(language) if language.eq_ignore_ascii_case("pt") => Self::Pt,
            _ => Self::En,
        }
    }

    pub fn text(self) -> &'static Text {
        match self {
            Self::Pt => &PT,
            Self::En => &EN,
        }
    }
}

/// The language in use, and how to change it.
#[derive(Clone, PartialEq)]
pub struct Language {
    pub lang: Lang,
    pub set: Callback<Lang>,
}

#[hook]
pub fn use_text() -> &'static Text {
    use_context::<Language>().unwrap().lang.text()
}

pub struct Text {
    pub lang: Lang,
    /// For `<html lang>`.
    pub tag: &'static str,
    /// Of the game, on the page and in its tab.
    pub title: &'static str,
    pub language: &'static str,

    // Everywhere
    pub start: &'static str,
    pub back: &'static str,
    pub leave: &'static str,
    pub home: &'static str,
    pub close: &'static str,
    pub you: &'static str,
    /// Of whoever left the name empty. From 1.
    pub player: fn(usize) -> String,
    /// "Ana, Bia e Léo".
    and: &'static str,
    /// "3 de 20".
    pub of: fn(usize, usize) -> String,
    pub pairs: fn(i64) -> String,
    pub pairs_of: fn(usize, usize) -> String,
    /// The word alone, after a number drawn bigger.
    pub pair_unit: fn(usize) -> &'static str,
    pub moves: fn(usize) -> String,
    pub points_mode: &'static str,
    pub time_mode: &'static str,
    pub sound: &'static str,
    pub sound_on: &'static str,
    pub sound_off: &'static str,

    // Lobby
    pub who_plays: &'static str,
    pub alone: &'static str,
    pub group: &'static str,
    pub online: &'static str,
    pub scoring: &'static str,
    pub points: &'static str,
    pub time: &'static str,
    pub play: &'static str,
    pub pick_theme: &'static str,
    pub all_n_themes: fn(usize) -> String,

    // Theme picker
    pub all_themes: &'static str,
    pub search_themes: &'static str,
    pub search_n_themes: fn(usize) -> String,
    pub themes_found: fn(usize) -> String,

    // Names
    pub who_will_play: &'static str,
    pub names_hint: fn(usize) -> String,
    pub name_of_player: fn(usize) -> String,
    pub remove: fn(&str) -> String,
    pub add_player: &'static str,

    // Board. Cards and pictures count from 1.
    pub card_down: fn(usize) -> String,
    pub card_up: fn(usize, usize) -> String,
    pub card_found: fn(usize, usize) -> String,
    pub card_found_by: fn(usize, usize, &str) -> String,
    /// For 2 or more pairs in a row.
    pub streak: fn(u32) -> String,

    // Game
    pub turn_of: fn(&str) -> String,
    pub next_player: &'static str,
    pub record: &'static str,
    pub moves_label: &'static str,
    pub pairs_label: &'static str,
    pub playing: &'static str,
    pub waiting: &'static str,
    pub finished: &'static str,
    pub later: &'static str,
    pub spy_cards: &'static str,
    pub spy: &'static str,
    pub spy_hint: &'static str,
    pub restart: &'static str,
    pub restart_hint: &'static str,
    pub go_home: &'static str,
    pub go_home_hint: &'static str,
    pub options: &'static str,
    pub more_options: &'static str,
    pub now_turn_of: fn(&str) -> String,
    /// Who finished, their time, and who is next.
    pub turn_change: fn(&str, &str, &str) -> String,

    // Results
    pub won: fn(&str) -> String,
    /// Several people, as one team.
    pub team_won: fn(&str) -> String,
    pub draw: &'static str,
    pub tied: fn(&str) -> String,
    pub well_done: &'static str,
    pub new_record: &'static str,
    pub found_all: fn(i32) -> String,
    /// How many seconds, or moves, the record fell by.
    pub found_all_faster: fn(i32, i64) -> String,
    pub found_all_fewer: fn(i32, i64) -> String,
    pub old_record: &'static str,
    pub play_again: &'static str,
    pub break_tie: &'static str,
    pub rematch: &'static str,
    pub minutes: &'static str,
    pub fastest: &'static str,
    pub seconds_behind: fn(i64) -> String,
    pub place: fn(usize) -> String,
    pub up_next: &'static str,
    pub other_theme: &'static str,

    pub new_version: &'static str,
    pub update: &'static str,

    // Online: entering
    pub play_online: &'static str,
    pub your_name: &'static str,
    pub join_room: &'static str,
    pub room_code: &'static str,
    pub join: &'static str,
    pub new_room: &'static str,
    pub new_room_hint: &'static str,
    pub create_room: &'static str,
    pub creating: &'static str,
    pub no_name: &'static str,
    pub short_code: &'static str,
    pub problem: fn(Problem) -> &'static str,

    // Online: the room
    pub entering: &'static str,
    pub reload: &'static str,
    pub reload_hint: &'static str,
    pub lost: &'static str,
    pub lost_title: &'static str,
    pub lost_hint: &'static str,
    pub try_now: &'static str,
    pub elsewhere: &'static str,
    pub elsewhere_hint: &'static str,
    pub play_here: &'static str,
    pub leave_room: &'static str,
    pub your_room: &'static str,
    pub room_of: fn(&str) -> String,
    /// In the place of a name.
    pub the_host: &'static str,
    pub link_hint: &'static str,
    pub send: &'static str,
    /// After `send`, with more space.
    pub send_invite: &'static str,
    pub copy_link: &'static str,
    pub copied: &'static str,
    pub not_copied: &'static str,
    pub in_the_room: &'static str,
    pub ready_of: fn(usize, usize) -> String,
    pub ready: &'static str,
    pub not_ready: &'static str,
    pub you_ready: &'static str,
    pub you_not_ready: &'static str,
    pub you_reconnecting: &'static str,
    pub reconnecting: &'static str,
    pub left: &'static str,
    pub remove_from_room: fn(&str) -> String,
    pub free_place: &'static str,
    /// Players that share a device.
    pub on_this_device: &'static str,
    pub with_player: fn(&str) -> String,
    pub add_on_this_device: &'static str,
    pub add_player_hint: &'static str,
    pub local_name: &'static str,
    pub no_name_local: &'static str,
    pub add: &'static str,
    pub teams_hint: &'static str,
    pub i_am_ready: &'static str,
    pub i_am_not_ready: &'static str,
    pub waiting_anyone: &'static str,
    pub waiting_people: fn(usize) -> String,
    pub waiting_for: fn(&str) -> String,
    pub waiting_start: fn(&str) -> String,
    pub change: &'static str,
    pub change_theme: &'static str,

    // Online: the match
    pub your_turn: &'static str,
    pub over: &'static str,
    pub next_match: &'static str,
    pub spying: &'static str,
    pub race: &'static str,
    pub race_short: &'static str,
    pub race_started: &'static str,
    pub race_starts_in: &'static str,
    pub same_cards: &'static str,

    // Online: results
    pub game_over: &'static str,
    pub nobody_here: &'static str,
    pub race_ends: &'static str,
    pub you_start_rematch: &'static str,
    pub starts_rematch: fn(&str) -> String,
    pub accept_rematch: &'static str,
    pub accepted: &'static str,
    pub deciding: &'static str,
    pub left_room: &'static str,
    pub suggestion: &'static str,
    pub next_theme: &'static str,
    /// After `change`, with more space.
    pub change_to: fn(&str) -> String,
    pub back_to_room: &'static str,
}

impl Text {
    pub fn names(&self, names: &[&str]) -> String {
        match names {
            [] => String::new(),
            [name] => name.to_string(),
            [others @ .., last] => format!("{} {} {last}", others.join(", "), self.and),
        }
    }

    /// The name of a player on this device, as typed or by position (from 0).
    pub fn name_or_player(&self, name: &str, position: usize) -> String {
        match name.trim() {
            "" => (self.player)(position + 1),
            name => name.to_string(),
        }
    }
}

fn count(n: i64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

static PT: Text = Text {
    lang: Lang::Pt,
    tag: "pt-BR",
    title: "Memória",
    language: "Idioma",

    start: "Começar",
    back: "Voltar",
    leave: "Sair",
    home: "Início",
    close: "Fechar",
    you: "Você",
    player: |n| format!("Jogador {n}"),
    and: "e",
    of: |n, all| format!("{n} de {all}"),
    pairs: |n| count(n, "par", "pares"),
    pairs_of: |n, all| format!("{n} de {all} pares"),
    pair_unit: |n| if n == 1 { "par" } else { "pares" },
    moves: |n| count(n as i64, "jogada", "jogadas"),
    points_mode: "por pontos",
    time_mode: "por tempo",
    sound: "Som",
    sound_on: "Som ligado",
    sound_off: "Som desligado",

    who_plays: "Quem joga",
    alone: "Sozinho",
    group: "Em grupo",
    online: "Online",
    scoring: "Pontuação",
    points: "Pontos",
    time: "Tempo",
    play: "Jogar",
    pick_theme: "Escolha o tema",
    all_n_themes: |n| format!("Todos os {n} temas"),

    all_themes: "Todos os temas",
    search_themes: "Buscar temas",
    search_n_themes: |n| format!("Buscar entre {n} temas"),
    themes_found: |n| match n {
        0 => "Nenhum tema com esse nome.".to_string(),
        n => count(n as i64, "tema", "temas"),
    },

    who_will_play: "Quem vai jogar?",
    names_hint: |max| format!("De 2 a {max} pessoas, neste aparelho. O primeiro da lista começa."),
    name_of_player: |n| format!("Nome do jogador {n}"),
    remove: |name| format!("Remover {name}"),
    add_player: "Adicionar jogador",

    card_down: |card| format!("Carta {card}, virada para baixo"),
    card_up: |card, picture| format!("Carta {card}, figura {picture}"),
    card_found: |card, picture| format!("Carta {card}, figura {picture}, par encontrado"),
    card_found_by: |card, picture, name| {
        format!("Carta {card}, figura {picture}, par encontrado por {name}")
    },
    streak: |n| match n {
        2 => "Boa!".to_string(),
        n => format!("{n} seguidas!"),
    },

    turn_of: |name| format!("Vez de {name}"),
    next_player: "Troca de vez",
    record: "Recorde",
    moves_label: "Jogadas",
    pairs_label: "Pares",
    playing: "Jogando",
    waiting: "Esperando",
    finished: "Terminou",
    later: "Depois",
    spy_cards: "Espiar as cartas",
    spy: "Espiar",
    spy_hint: "Só antes da primeira carta",
    restart: "Recomeçar",
    restart_hint: "Embaralha e zera o placar",
    go_home: "Voltar ao início",
    go_home_hint: "A partida atual se perde",
    options: "Opções",
    more_options: "Mais opções",
    now_turn_of: |name| format!("Agora é a vez de {name}"),
    turn_change: |last, time, next| {
        format!(
            "{last} terminou em {time}. O relógio só começa quando {next} virar a primeira carta."
        )
    },

    won: |name| format!("{name} venceu!"),
    team_won: |names| format!("{names} venceram!"),
    draw: "Empate!",
    tied: |names| format!("{names} empataram. Que tal desempatar?"),
    well_done: "Muito bem!",
    new_record: "Novo recorde!",
    found_all: |pairs| format!("Você achou os {pairs} pares."),
    found_all_faster: |pairs, by| {
        let by = count(by, "segundo", "segundos");
        format!("Você achou os {pairs} pares {by} mais rápido.")
    },
    found_all_fewer: |pairs, by| {
        let by = count(by, "jogada", "jogadas");
        format!("Você achou os {pairs} pares com {by} a menos.")
    },
    old_record: "Recorde anterior",
    play_again: "Jogar de novo",
    break_tie: "Desempatar",
    rematch: "Revanche",
    minutes: "min",
    fastest: "Mais rápido",
    seconds_behind: |seconds| format!("{seconds} s atrás"),
    place: |n| format!("{n}º"),
    up_next: "A seguir",
    other_theme: "Ou outro tema",

    new_version: "Tem uma versão nova",
    update: "Atualizar",

    play_online: "Jogar online",
    your_name: "Seu nome",
    join_room: "Entrar numa sala",
    room_code: "Código da sala",
    join: "Entrar",
    new_room: "Criar uma sala",
    new_room_hint: "Você escolhe o tema e a pontuação, e chama até 3 amigos por link ou código.",
    create_room: "Criar sala",
    creating: "Criando…",
    no_name: "Escreva seu nome primeiro.",
    short_code: "O código tem 4 letras ou números.",
    problem: |problem| match problem {
        Problem::NoRoom => "Não achamos essa sala. Confira o código.",
        Problem::Full => "Essa sala já está cheia.",
        Problem::Removed => "O dono da sala tirou você.",
        Problem::Elsewhere => "Essa sala está aberta em outra aba.",
        Problem::OldVersion => "O jogo foi atualizado. Atualize para entrar na sala.",
        Problem::TooManyTries => "Muitas tentativas. Espere um minuto e tente de novo.",
        Problem::NoSignal => "Sem conexão. Confira a internet e tente de novo.",
        Problem::NameTaken => "Já tem alguém com esse nome na sala. Use outro.",
        Problem::TooFewPlayers => "Falta gente para começar.",
        Problem::Other => "Algo deu errado. Tente de novo.",
    },

    entering: "Entrando na sala…",
    reload: "Atualize o jogo",
    reload_hint: "Este tema é novo.",
    lost: "Conexão perdida",
    lost_title: "Sua conexão caiu",
    lost_hint: "Tentando voltar. Seu lugar e seus pares ficam guardados.",
    try_now: "Tentar agora",
    elsewhere: "Aberta em outra aba",
    elsewhere_hint: "Você está jogando nesta sala em outra aba.",
    play_here: "Jogar aqui",
    leave_room: "Sair da sala",
    your_room: "Sua sala",
    room_of: |name| format!("Sala de {name}"),
    the_host: "quem criou",
    link_hint: "Quem abrir o link entra direto na sala.",
    send: "Enviar",
    send_invite: "convite",
    copy_link: "Copiar link",
    copied: "Link copiado.",
    not_copied: "Não deu para copiar. Passe o código.",
    in_the_room: "Na sala",
    ready_of: |n, all| format!("{n} de {all} prontos"),
    ready: "Pronto",
    not_ready: "Não pronto",
    you_ready: "Você, pronto",
    you_not_ready: "Você, não pronto",
    you_reconnecting: "Você, voltando…",
    reconnecting: "Voltando…",
    left: "Saiu",
    remove_from_room: |name| format!("Tirar {name} da sala"),
    free_place: "Lugar livre",
    on_this_device: "Neste aparelho",
    with_player: |name| format!("Com {name}"),
    add_on_this_device: "Jogador neste aparelho",
    add_player_hint: "Joga com você, neste aparelho.",
    local_name: "Nome do jogador",
    no_name_local: "Escreva o nome primeiro.",
    add: "Adicionar",
    teams_hint: "Por tempo, quem divide o aparelho joga em equipe.",
    i_am_ready: "Estou pronto",
    i_am_not_ready: "Não estou pronto",
    waiting_anyone: "Esperando alguém entrar",
    waiting_people: |n| format!("Esperando {n} pessoas"),
    waiting_for: |names| format!("Esperando {names}"),
    waiting_start: |name| format!("Esperando {name} começar"),
    change: "Trocar",
    change_theme: "Trocar tema",

    your_turn: "Sua vez",
    over: "Fim",
    next_match: "Você entra na próxima partida",
    spying: "Espiando as cartas",
    race: "Todos ao mesmo tempo",
    race_short: "Todos juntos",
    race_started: "A corrida já começou. Você entra na próxima partida.",
    race_starts_in: "A corrida começa em ",
    same_cards: "As cartas são iguais para todos",

    game_over: "Fim de jogo",
    nobody_here: "Não tem mais ninguém na sala.",
    race_ends: "A corrida acaba quando alguém acha todos os pares.",
    you_start_rematch: "Você começa a revanche quando quiser.",
    starts_rematch: |name| format!("{name} começa a revanche."),
    accept_rematch: "Topo a revanche",
    accepted: "Topou",
    deciding: "Decidindo…",
    left_room: "Saiu da sala",
    suggestion: "Sugestão",
    next_theme: "Próximo tema da sala",
    change_to: |theme| format!("para {theme}"),
    back_to_room: "Voltar à sala",
};

static EN: Text = Text {
    lang: Lang::En,
    tag: "en",
    title: "Memory",
    language: "Language",

    start: "Start",
    back: "Back",
    leave: "Leave",
    home: "Home",
    close: "Close",
    you: "You",
    player: |n| format!("Player {n}"),
    and: "and",
    of: |n, all| format!("{n} of {all}"),
    pairs: |n| count(n, "pair", "pairs"),
    pairs_of: |n, all| format!("{n} of {all} pairs"),
    pair_unit: |n| if n == 1 { "pair" } else { "pairs" },
    moves: |n| count(n as i64, "move", "moves"),
    points_mode: "for points",
    time_mode: "timed",
    sound: "Sound",
    sound_on: "Sound on",
    sound_off: "Sound off",

    who_plays: "Who's playing",
    alone: "Solo",
    group: "Group",
    online: "Online",
    scoring: "Scoring",
    points: "Points",
    time: "Time",
    play: "Play",
    pick_theme: "Pick a theme",
    all_n_themes: |n| format!("All {n} themes"),

    all_themes: "All themes",
    search_themes: "Search themes",
    search_n_themes: |n| format!("Search {n} themes"),
    themes_found: |n| match n {
        0 => "No theme with that name.".to_string(),
        n => count(n as i64, "theme", "themes"),
    },

    who_will_play: "Who's playing?",
    names_hint: |max| format!("2 to {max} people, on this device. The first on the list starts."),
    name_of_player: |n| format!("Name of player {n}"),
    remove: |name| format!("Remove {name}"),
    add_player: "Add player",

    card_down: |card| format!("Card {card}, face down"),
    card_up: |card, picture| format!("Card {card}, picture {picture}"),
    card_found: |card, picture| format!("Card {card}, picture {picture}, pair found"),
    card_found_by: |card, picture, name| {
        format!("Card {card}, picture {picture}, pair found by {name}")
    },
    streak: |n| match n {
        2 => "Nice!".to_string(),
        n => format!("{n} in a row!"),
    },

    turn_of: |name| format!("{name}'s turn"),
    next_player: "Next player",
    record: "Best",
    moves_label: "Moves",
    pairs_label: "Pairs",
    playing: "Playing",
    waiting: "Waiting",
    finished: "Finished",
    later: "Up later",
    spy_cards: "Peek at the cards",
    spy: "Peek",
    spy_hint: "Only before the first card",
    restart: "Restart",
    restart_hint: "Shuffles and resets the score",
    go_home: "Back to home",
    go_home_hint: "You'll lose this game",
    options: "Options",
    more_options: "More options",
    now_turn_of: |name| format!("It's {name}'s turn"),
    turn_change: |last, time, next| {
        format!(
            "{last} finished in {time}. The clock only starts when {next} flips the first card."
        )
    },

    won: |name| format!("{name} won!"),
    team_won: |names| format!("{names} won!"),
    draw: "It's a tie!",
    tied: |names| format!("{names} tied. How about a tiebreaker?"),
    well_done: "Well done!",
    new_record: "New record!",
    found_all: |pairs| format!("You found all {pairs} pairs."),
    found_all_faster: |pairs, by| {
        let by = count(by, "second", "seconds");
        format!("You found all {pairs} pairs {by} faster.")
    },
    found_all_fewer: |pairs, by| {
        let by = count(by, "fewer move", "fewer moves");
        format!("You found all {pairs} pairs with {by}.")
    },
    old_record: "Previous best",
    play_again: "Play again",
    break_tie: "Break the tie",
    rematch: "Rematch",
    minutes: "min",
    fastest: "Fastest",
    seconds_behind: |seconds| format!("{seconds}s behind"),
    place: |n| {
        let suffix = match (n % 10, n % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        format!("{n}{suffix}")
    },
    up_next: "Up next",
    other_theme: "Or another theme",

    new_version: "There's a new version",
    update: "Update",

    play_online: "Play online",
    your_name: "Your name",
    join_room: "Join a room",
    room_code: "Room code",
    join: "Join",
    new_room: "Create a room",
    new_room_hint: "You pick the theme and scoring, and invite up to 3 friends by link or code.",
    create_room: "Create room",
    creating: "Creating…",
    no_name: "Enter your name first.",
    short_code: "The code has 4 letters or numbers.",
    problem: |problem| match problem {
        Problem::NoRoom => "We couldn't find that room. Check the code.",
        Problem::Full => "That room is full.",
        Problem::Removed => "The host removed you from the room.",
        Problem::Elsewhere => "That room is open in another tab.",
        Problem::OldVersion => "There's a newer game. Update to join the room.",
        Problem::TooManyTries => "Too many tries. Wait a minute and try again.",
        Problem::NoSignal => "No connection. Check your internet and try again.",
        Problem::NameTaken => "Someone in the room already has that name. Try another.",
        Problem::TooFewPlayers => "Not enough people to start.",
        Problem::Other => "Something went wrong. Try again.",
    },

    entering: "Joining the room…",
    reload: "Update the game",
    reload_hint: "This theme is new.",
    lost: "Connection lost",
    lost_title: "You lost connection",
    lost_hint: "Trying to reconnect. Your place and your pairs are safe.",
    try_now: "Try now",
    elsewhere: "Open in another tab",
    elsewhere_hint: "You're playing in this room in another tab.",
    play_here: "Play here",
    leave_room: "Leave room",
    your_room: "Your room",
    room_of: |name| format!("{name}'s room"),
    the_host: "the host",
    link_hint: "Anyone who opens the link joins right away.",
    send: "Send",
    send_invite: "invite",
    copy_link: "Copy link",
    copied: "Link copied.",
    not_copied: "Couldn't copy. Share the code instead.",
    in_the_room: "In the room",
    ready_of: |n, all| format!("{n} of {all} ready"),
    ready: "Ready",
    not_ready: "Not ready",
    you_ready: "You, ready",
    you_not_ready: "You, not ready",
    you_reconnecting: "You, reconnecting…",
    reconnecting: "Reconnecting…",
    left: "Left",
    remove_from_room: |name| format!("Remove {name} from the room"),
    free_place: "Open spot",
    on_this_device: "On this device",
    with_player: |name| format!("With {name}"),
    add_on_this_device: "Player on this device",
    add_player_hint: "They play with you, on this device.",
    local_name: "Player's name",
    no_name_local: "Enter a name first.",
    add: "Add",
    teams_hint: "In a race, people sharing a device play as a team.",
    i_am_ready: "I'm ready",
    i_am_not_ready: "I'm not ready",
    waiting_anyone: "Waiting for someone to join",
    waiting_people: |n| format!("Waiting for {n} people"),
    waiting_for: |names| format!("Waiting for {names}"),
    waiting_start: |name| format!("Waiting for {name} to start"),
    change: "Change",
    change_theme: "Change theme",

    your_turn: "Your turn",
    over: "The end",
    next_match: "You'll join the next match",
    spying: "Peeking at the cards",
    race: "Everyone at once",
    race_short: "All at once",
    race_started: "The race already started. You'll join the next match.",
    race_starts_in: "The race starts in ",
    same_cards: "Everyone gets the same cards",

    game_over: "Game over",
    nobody_here: "There's no one else in the room.",
    race_ends: "The race ends when someone finds every pair.",
    you_start_rematch: "Start the rematch whenever you like.",
    starts_rematch: |name| format!("{name} starts the rematch."),
    accept_rematch: "I'm in for a rematch",
    accepted: "Ready",
    deciding: "Deciding…",
    left_room: "Left the room",
    suggestion: "Suggestion",
    next_theme: "The room's next theme",
    change_to: |theme| format!("to {theme}"),
    back_to_room: "Back to room",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_browser() {
        for tag in ["pt", "pt-BR", "pt-PT", "PT-br"] {
            assert_eq!(Lang::from_tag(tag), Lang::Pt, "{tag}");
        }
        for tag in ["en-US", "es", "", "ptx"] {
            assert_eq!(Lang::from_tag(tag), Lang::En, "{tag}");
        }
    }

    #[test]
    fn plurals_places_and_lists() {
        assert_eq!((PT.pairs)(1), "1 par");
        assert_eq!((EN.pairs)(20), "20 pairs");
        assert_eq!(
            (EN.found_all_fewer)(20, 1),
            "You found all 20 pairs with 1 fewer move."
        );
        let places: Vec<_> = [1, 2, 3, 4, 11, 22].map(EN.place).into();
        assert_eq!(places, ["1st", "2nd", "3rd", "4th", "11th", "22nd"]);
        assert_eq!(PT.names(&["Ana", "Bia", "Léo"]), "Ana, Bia e Léo");
        assert_eq!(EN.names(&["Ana", "Bia"]), "Ana and Bia");
        assert_eq!(EN.name_or_player(" ", 1), "Player 2");
    }
}
