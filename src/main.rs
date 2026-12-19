//! A launcher for Raze on Sailfish OS: the games in Documents/Games and on memory cards on a shelf, sideways like the games.
//!
//!   raze                       one game starts at once, more come on the shelf, none get the page that says how
//!   --games DIR                the games' folder, instead of Documents/Games, the memory cards' Games and ~/games
//!   --run PROGRAM              what starts a game: PROGRAM <main file> [Raze's arguments]; without it the package's
//!                              ../libexec/raze/run.sh beside this program (/usr/bin/raze)
//!   --held 1|3                 as if the phone was held so: 1 its left side up, 3 its right side
//!   --shot FILE                writes a frame to FILE (PPM, as the compositor gets it) after two seconds
//!   --for SECONDS              closes by itself
//!
//! What Raze prints goes to ~/.cache/raze/last-run.log.
mod games;
mod shelf;

use games::{Choice, State};
use shelf::Shelf;
use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use ui::sys::leave;

#[derive(Default)]
struct Options {
    games: Option<PathBuf>,
    run: Option<PathBuf>,
    held: Option<usize>,
    shot: Option<PathBuf>,
    seconds: Option<u64>,
}
fn options() -> Result<Options, String> {
    let mut o = Options::default();
    let mut a = std::env::args().skip(1);
    while let Some(k) = a.next() {
        let mut value = || a.next().ok_or(format!("{k} needs a value"));
        match k.as_str() {
            "--games" => o.games = Some(value()?.into()),
            "--run" => o.run = Some(value()?.into()),
            "--held" => o.held = Some(value()?.parse().ok().filter(|t| [1, 3].contains(t)).ok_or("--held is 1 or 3")?),
            "--shot" => o.shot = Some(value()?.into()),
            "--for" => o.seconds = Some(value()?.parse().map_err(|e| format!("--for: {e}"))?),
            _ => return Err(format!("{k}? See the top of src/main.rs")),
        }
    }
    Ok(o)
}

/// Raze with the game, as run.sh wants it; what it prints goes to the log.
fn raze(run: &Path, log: &Path, c: &Choice) -> Result<Command, String> {
    let out = log
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| File::create(log))
        .map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(run);
    cmd.arg(&c.main).args(&c.args).stdout(out).stderr(err);
    Ok(cmd)
}
fn seconds() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn main() {
    let stop = |code: i32, e: String| -> ! {
        eprintln!("{e}");
        leave(code)
    };
    let o = options().unwrap_or_else(|e| stop(2, e));
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| stop(1, "HOME is not set".into())));
    // the package's place: /usr/bin/raze runs /usr/libexec/raze/run.sh
    let run = o.run.clone().unwrap_or_else(|| {
        let exe = std::env::current_exe().unwrap_or_else(|e| stop(1, format!("this program's place: {e}")));
        exe.ancestors().nth(2).unwrap_or(Path::new("/")).join("libexec/raze/run.sh")
    });
    let log = home.join(".cache/raze/last-run.log");
    let state_file = home.join(".local/share/sharan-games/state");
    let games = games::scan(&o.games.clone().map_or_else(|| games::roots(&home), |g| vec![g]));
    let mut state = State::load(&state_file);
    let mut start = None;
    if games.len() == 1 {
        // one game: no shelf, Raze takes the launcher's place
        state.start(&games[0].id, 0, seconds());
        let _ = state.save(&state_file); // a lost date of play is no reason not to play
        let e = raze(&run, &log, &games[0].choices[0]).map(|mut c| c.exec().to_string());
        stop(1, format!("{}: {}", run.display(), e.unwrap_or_else(|e| e)));
    }
    if state.always {
        start = state.last.as_ref().and_then(|(id, c)| games.iter().position(|g| g.id == *id).map(|g| (g, *c)));
    }
    let pictures = games.iter().map(|g| shelf::pictures(g.poster.as_ref())).collect();
    let mut app = Shelf::new(games, pictures, state, state_file);
    if let Some(t) = o.held {
        ui::held::pretend(t);
    }
    if let Some(s) = o.seconds {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(s));
            ui::sys::leave(0);
        });
    }
    let mut ui = None;
    loop {
        if let Some((g, c)) = start.take() {
            let game = &app.games[g];
            let choice = game.choices.get(c).unwrap_or(&game.choices[0]).clone();
            app.state.start(&game.id.clone(), c, seconds());
            if let Err(e) = app.state.save(&app.state_file) {
                eprintln!("{}: {e}", app.state_file.display());
            }
            match raze(&run, &log, &choice).and_then(|mut cmd| cmd.status().map_err(|e| e.to_string())) {
                Ok(s) if !s.success() => eprintln!("{} ended: {s}", run.display()),
                Ok(_) => {}
                Err(e) => eprintln!("{}: {e}", run.display()),
            }
        }
        if ui.is_none() {
            ui = Some(ui::Ui::new().unwrap_or_else(|e| stop(1, format!("no window: {e}"))));
        }
        let Some(ui) = ui.as_mut() else { break };
        if let Some(shot) = o.shot.clone() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(2));
                ui::save_frame(shot);
                ui::wake();
            });
        }
        let ready = app;
        app = ui
            .run("Raze", "raze", move |_| {
                ui::held::in_sight(true);
                ready
            })
            .unwrap_or_else(|e| stop(1, format!("no window: {e}")));
        ui::held::in_sight(false);
        match app.launch.take() {
            Some(g) => start = Some((g, app.choice[g])),
            None => break, // closed
        }
    }
    leave(0);
}
