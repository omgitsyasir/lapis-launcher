//! The Lapis HUD on Rune: a click-through overlay in a corner of the game's screen.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accent;
mod args;
mod control;
mod hud;
mod icons;
mod ipc;
mod link;
mod placement;
mod session;
mod system;
mod theme;
mod ticker;
mod view;

use std::process::ExitCode;
use std::sync::atomic::Ordering;
use std::time::Instant;

use rune::{App, AppSpec, Cx, El, OverlayInput, OverlayOptions, OverlaySpec, RendererKind, el};

use args::Args;
use control::Control;
use hud::Hud;
use ipc::Config;

const OVERLAY: &str = "lapis-rune-hud";
/// Rune's own flags for rendering without a window; with one of them all arguments are Rune's.
const HEADLESS: &[&str] = &[
    "--snap",
    "--strip",
    "--tree",
    "--script",
    "--frames",
    "--trace",
    "--list-scenes",
    "--list-windows",
];

type Scene = (&'static str, fn(&mut Hud));

const SCENES: &[Scene] = &[
    ("compact", |hud| {
        hud::sample(hud, Instant::now());
        hud.session.set_paused(false, Instant::now());
    }),
    ("expanded", |hud| {
        hud.set_expanded(true, Instant::now());
        hud::sample(hud, Instant::now());
        hud.session.set_paused(false, Instant::now());
    }),
    // For looking at the motion with `--strip`, whatever this machine prefers.
    ("motion", |hud| {
        hud::sample(hud, Instant::now());
        hud.full_motion = true;
    }),
    ("suspended", |hud| {
        hud.set_expanded(true, Instant::now());
        hud::sample(hud, Instant::now());
    }),
    ("long-name", |hud| {
        hud.set_expanded(true, Instant::now());
        hud::sample(hud, Instant::now());
        hud.game = Some("The Legend of Heroes: Trails in the Sky the 3rd".into());
        hud.accent = accent::Accent([245, 158, 11]);
        hud.clock = "10:47 PM".into();
        hud.readings = system::Readings::default();
    }),
];

fn overlay_spec(args: &Args) -> OverlaySpec<Hud> {
    OverlaySpec::new(OVERLAY, view::WINDOW, view::root)
        .edge(args.corner.edge())
        .align(args.corner.align())
        // Every click goes to the game, and the overlay never takes its focus.
        .options(OverlayOptions {
            input: OverlayInput::None,
            ..OverlayOptions::default()
        })
        // The GPU is the game's. Drawing this little on the CPU also keeps the graphics driver
        // out of the process, and AMD's kept a whole core busy here.
        .renderer(RendererKind::Cpu)
        .animate_reveal()
        .scenes(SCENES)
}

fn app(args: &Args) -> App<Control> {
    // The app itself has no window, so its view is never seen.
    let nothing: fn(&Control, &mut Cx<Control>) -> El = |_, _| el();
    App::new(AppSpec::new(
        "Lapis HUD",
        (1.0, 1.0),
        Control::default,
        nothing,
    ))
    .windowless()
    .global_shortcut(&args.toggle_key, control::on_toggle)
    .global_shortcut(&args.mode_key, control::on_mode)
}

fn start(args: &Args, config: Option<Config>) -> std::io::Result<()> {
    let mut app = app(args).args([]);
    let overlay = app.overlay(overlay_spec(args), Hud::new(args, Instant::now()));
    let control = Control {
        overlay: Some(overlay.clone()),
        ..Control::default()
    };
    control
        .flags
        .expanded
        .store(args.expanded, Ordering::Relaxed);
    ticker::spawn(overlay.clone(), control.flags.clone())?;
    if let Some(config) = config {
        link::spawn(config, overlay, app.handle())?;
    }
    if !args.hidden {
        control.set_visible(true);
    }
    // A starter that may itself quit can't be relied on to stop this.
    if let Some(lasts) = args.lasts {
        std::thread::Builder::new().spawn(move || {
            std::thread::sleep(lasts);
            std::process::exit(0);
        })?;
    }
    app.init(move || control).run();
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|arg| HEADLESS.contains(&arg.as_str())) {
        let args = Args::default();
        let mut app = app(&args).args(argv);
        let overlay = app.overlay(overlay_spec(&args), Hud::new(&args, Instant::now()));
        overlay.show();
        let control = Control {
            overlay: Some(overlay),
            ..Control::default()
        };
        control.flags.visible.store(true, Ordering::Relaxed);
        app.init(move || control).run();
        return ExitCode::SUCCESS;
    }
    let ready = args::parse(argv).and_then(|args| {
        let config = Config::from_env()?;
        match config.is_none() && args.game.is_none() {
            true => Err(args::USAGE.into()),
            false => Ok((args, config)),
        }
    });
    let (args, config) = match ready {
        Ok(ready) => ready,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    match start(&args, config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lapis-rune-hud: can't start: {error}");
            ExitCode::FAILURE
        }
    }
}
