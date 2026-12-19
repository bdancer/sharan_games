//! The games in Documents/Games and on memory cards, one folder each, known by the main file that Raze starts them with; their add-ons; and what
//! the launcher remembers between starts.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// One way to start a game: the main file for run.sh, and more arguments for Raze.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub label: String,
    pub main: PathBuf,
    pub args: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct Game {
    /// The folder's name: the launcher remembers the game by it.
    pub id: String,
    pub title: String,
    /// Which release it is, if the main file tells; may be empty.
    pub edition: String,
    pub poster: Option<PathBuf>,
    /// The game itself first, then its add-ons.
    pub choices: Vec<Choice>,
}

/// The main file, other files it cannot do without, and the game's name. Ion Fury is not here: this Raze has no
/// support for it (no entry in its grpinfo.txt).
const KNOWN: [(&str, &[&str], &str); 5] = [
    ("DUKE3D.GRP", &[], "Duke Nukem 3D"),
    ("BLOOD.RFF", &["SOUNDS.RFF"], "Blood"),
    ("SW.GRP", &[], "Shadow Warrior"),
    ("REDNECK.GRP", &[], "Redneck Rampage"),
    ("STUFF.DAT", &[], "Exhumed"),
];
/// The size of a main file tells its edition, as in Raze's grpinfo.txt.
const EDITIONS: &[(u64, &str)] = &[
    (26_524_524, "Version 1.3D"),
    (44_356_548, "Atomic Edition"),
    (44_486_702, "Atomic Edition"),
    (44_348_015, "Plutonium Pak"),
    (8_200_353, "Version 1.0"),
    (8_231_173, "Version 1.1"),
    (9_570_681, "One Unit Whole Blood"),
    (191_798_609, "Rides Again"),
    (27_020_745, "Powerslave"),
];
/// Duke Nukem 3D's add-ons that come as a GRP of their own beside DUKE3D.GRP: Raze starts them by that file.
const DUKE_ADDONS: [(&str, &str); 3] =
    [("DUKEDC.GRP", "Duke It Out in D.C."), ("NWINTER.GRP", "Nuclear Winter"), ("VACATION.GRP", "Caribbean")];

/// A file in `dir` by its name in any case: game files come in upper and lower case.
fn find(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    entries.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name)).map(|e| e.path())
}
fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> =
        fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
    dirs.sort();
    dirs
}

/// Where games are: Documents/Games, Games on each memory card (/run/media/<user>/<card>), and ~/games, where Raze
/// 0.1.1 looked for them. Raze's sandbox lets it see only these.
pub fn roots(home: &Path) -> Vec<PathBuf> {
    let cards = sorted_dirs(Path::new("/run/media")).into_iter().flat_map(|user| sorted_dirs(&user)).map(|card| card.join("Games"));
    [home.join("Documents/Games")].into_iter().chain(cards).chain([home.join("games")]).collect()
}

/// Every game in a folder of its own under the roots, by folder name; of two folders with the same name, the first.
pub fn scan(roots: &[PathBuf]) -> Vec<Game> {
    let mut games: Vec<Game> = Vec::new();
    for g in roots.iter().flat_map(|root| sorted_dirs(root)).filter_map(|dir| game(&dir)) {
        if !games.iter().any(|h| h.id == g.id) {
            games.push(g);
        }
    }
    games
}
fn game(dir: &Path) -> Option<Game> {
    let (main, title) = KNOWN.iter().find_map(|(main, needs, title)| {
        let main = find(dir, main)?;
        needs.iter().all(|n| find(dir, n).is_some()).then_some((main, *title))
    })?;
    let size = fs::metadata(&main).map(|m| m.len()).unwrap_or(0);
    let known = EDITIONS.iter().find(|e| e.0 == size).map(|e| e.1);
    let mut choices = vec![Choice { label: known.unwrap_or(title).into(), main: main.clone(), args: vec![] }];
    if title == "Duke Nukem 3D" {
        for (file, label) in DUKE_ADDONS {
            choices.extend(find(dir, file).map(|main| Choice { label: label.into(), main, args: vec![] }));
        }
    }
    // An add-on in a folder of its own, as Blood: Fresh Supply keeps Cryptic Passage: Raze knows it by its script
    // (grpinfo.txt) and picks it with -ini before the main file.
    // A Duke add-on that Raze doesn't know by its checksum (a repacked Nuclear Winter): its .grp is loaded over the game
    // with -file, and its .con, if there is one, is loaded the same way and is the main script.
    for addon in sorted_dirs(&dir.join("addons")) {
        let names: Vec<String> =
            fs::read_dir(&addon).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        let ending = |end: &str| names.iter().find(|n| n.to_ascii_lowercase().ends_with(end)).cloned();
        let Some(name) = addon.file_name() else { continue };
        let args = match (ending(".grp"), ending(".ini"), ending(".con")) {
            (Some(grp), _, con) => {
                let mut args = vec!["-file".into(), addon.join(grp).to_string_lossy().into_owned()];
                // Raze looks the -con name up among the files it loaded, so the script is loaded too
                args.extend(
                    con.map(|c| ["-file".into(), addon.join(&c).to_string_lossy().into_owned(), "-con".into(), c]).into_iter().flatten(),
                );
                args
            }
            (None, Some(script), _) | (None, None, Some(script)) => vec!["-ini".into(), script],
            (None, None, None) => continue,
        };
        choices.push(Choice { label: name.to_string_lossy().into(), main: main.clone(), args });
    }
    let fresh_supply = title == "Blood" && find(dir, "BloodEX.kpf").is_some();
    Some(Game {
        id: dir.file_name()?.to_string_lossy().into(),
        title: title.into(),
        edition: if fresh_supply { "Fresh Supply" } else { known.unwrap_or("") }.into(),
        poster: find(dir, "poster.jpg"),
        choices,
    })
}

/// What the launcher remembers, in a small text file: one setting and line per game, fields split by tabs.
#[derive(Debug, Default, PartialEq)]
pub struct State {
    /// Start the last game at once, without the shelf.
    pub always: bool,
    /// The game last started and which of its choices.
    pub last: Option<(String, usize)>,
    /// When each game was last started, in seconds since 1970.
    pub played: Vec<(String, i64)>,
}
impl State {
    pub fn load(file: &Path) -> State {
        let mut s = State::default();
        for line in fs::read_to_string(file).unwrap_or_default().lines() {
            match line.split('\t').collect::<Vec<_>>()[..] {
                ["always", on] => s.always = on == "1",
                ["last", id, choice] => s.last = Some((id.into(), choice.parse().unwrap_or(0))),
                ["played", id, at] => s.played.extend(at.parse().ok().map(|at| (id.to_string(), at))),
                _ => {} // a line of a later version
            }
        }
        s
    }
    pub fn save(&self, file: &Path) -> io::Result<()> {
        let mut text = format!("always\t{}\n", self.always as u8);
        if let Some((id, choice)) = &self.last {
            text += &format!("last\t{id}\t{choice}\n");
        }
        for (id, at) in &self.played {
            text += &format!("played\t{id}\t{at}\n");
        }
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(file, text)
    }
    pub fn played(&self, id: &str) -> Option<i64> {
        self.played.iter().find(|p| p.0 == id).map(|p| p.1)
    }
    /// A game starts now.
    pub fn start(&mut self, id: &str, choice: usize, now: i64) {
        self.last = Some((id.into(), choice));
        self.played.retain(|p| p.0 != id);
        self.played.push((id.into(), now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_games_and_addons() {
        let root = std::env::temp_dir().join(format!("sharan-games-test-{}", std::process::id()));
        let files = [
            "duke/DUKE3D.GRP",
            "duke/dukedc.grp",
            "duke/addons/Nuclear Winter/Game-NW.grp",
            "duke/addons/Nuclear Winter/Game-NW.con",
            "blood/BLOOD.RFF",
            "blood/sounds.rff",
            "blood/BloodEX.kpf",
            "blood/poster.jpg",
            "blood/addons/Cryptic Passage/CRYPTIC.INI",
            "half/BLOOD.RFF", // without its sounds: not a game
            "other/readme.txt",
        ];
        for f in files {
            let p = root.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b"").unwrap();
        }
        // a folder of the same name in a later root is left out
        let games = scan(&[root.clone(), root.join("duke")]);
        assert_eq!(games.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(), ["Blood", "Duke Nukem 3D"]);
        let blood = &games[0];
        assert_eq!((blood.edition.as_str(), blood.poster.clone()), ("Fresh Supply", Some(root.join("blood/poster.jpg"))));
        let cryptic = &blood.choices[1];
        assert_eq!(
            (cryptic.label.as_str(), &cryptic.main, &cryptic.args[..]),
            ("Cryptic Passage", &root.join("blood/BLOOD.RFF"), &["-ini".to_string(), "CRYPTIC.INI".into()][..])
        );
        let duke = &games[1];
        assert_eq!(
            duke.choices.iter().map(|c| c.label.as_str()).collect::<Vec<_>>(),
            ["Duke Nukem 3D", "Duke It Out in D.C.", "Nuclear Winter"]
        );
        assert_eq!((duke.choices[1].main.clone(), duke.poster.clone()), (root.join("duke/dukedc.grp"), None));
        let winter = root.join("duke/addons/Nuclear Winter");
        let path = |f: &str| winter.join(f).to_string_lossy().into_owned();
        assert_eq!(
            (&duke.choices[2].main, &duke.choices[2].args[..]),
            (
                &root.join("duke/DUKE3D.GRP"),
                &["-file".to_string(), path("Game-NW.grp"), "-file".into(), path("Game-NW.con"), "-con".into(), "Game-NW.con".into()][..]
            )
        );

        // what it remembers comes back as it was
        let file = root.join("state");
        let mut s = State { always: true, ..State::default() };
        s.start("blood", 1, 100);
        s.start("duke", 0, 50);
        s.start("blood", 0, 200);
        s.save(&file).unwrap();
        let back = State::load(&file);
        assert_eq!(back, s);
        assert_eq!((back.played("blood"), back.played("none"), back.last), (Some(200), None, Some(("blood".into(), 0))));

        for f in files.iter().copied().chain(["state"]) {
            fs::remove_file(root.join(f)).unwrap();
        }
        for d in [
            "blood/addons/Cryptic Passage",
            "blood/addons",
            "blood",
            "duke/addons/Nuclear Winter",
            "duke/addons",
            "duke",
            "half",
            "other",
            "",
        ] {
            fs::remove_dir(root.join(d)).unwrap();
        }
    }
}
