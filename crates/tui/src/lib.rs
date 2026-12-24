//! Driving adapter: terminal viewer.
#![forbid(unsafe_code)]

mod model;
mod ui;

use std::io::{self, stdout};
use std::time::Duration;

use parabok_app::App;
use parabok_domain::{Error, IO_FAILURE, Result, coded};
use model::{Command, Model, Screen};
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::prelude::{CrosstermBackend, Terminal};

pub use model::{Command as TuiCommand, Model as TuiModel};

const TICK: Duration = Duration::from_millis(250);
const REFRESH: Duration = Duration::from_secs(2);

struct Restorer;

impl Drop for Restorer {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen);
    }
}

pub fn run(app: &App) -> Result<()> {
    enable_raw_mode().map_err(io_err)?;
    execute!(stdout(), EnterAlternateScreen).map_err(io_err)?;
    let _restorer = Restorer;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout())).map_err(io_err)?;
    let mut model = Model::load(app)?;
    loop {
        terminal
            .draw(|frame| ui::draw(frame, &model))
            .map_err(io_err)?;
        if event::poll(TICK).map_err(io_err)?
            && let Event::Key(key) = event::read().map_err(io_err)?
            && key.kind == KeyEventKind::Press
        {
            let command = model.on_key(key.code);
            match apply(app, &mut model, command) {
                Ok(true) => break,
                Ok(false) => {}
                Err(err) => model.message = err.to_string(),
            }
        }
        if !model.typing
            && model.refreshed.elapsed() >= REFRESH
            && let Err(err) = model.reload(app)
        {
            model.message = err.to_string();
            model.refreshed = std::time::Instant::now();
        }
    }
    Ok(())
}

fn apply(app: &App, model: &mut Model, command: Command) -> Result<bool> {
    match command {
        Command::Quit => return Ok(true),
        Command::None => {}
        Command::Reload => model.reload(app)?,
        Command::LoadFrontier(campaign) => {
            model.open_campaign(app, &campaign)?;
            model.screen = Screen::Frontier;
        }
        Command::LoadDetail(id) => {
            model.detail = Some(app.why(&id)?);
            model.lineage_idx = 0;
            model.screen = Screen::Detail;
        }
        Command::Peek(id) => {
            model.detail = Some(app.why(&id)?);
            model.lineage_idx = 0;
        }
        Command::LoadCompare(left, right) => {
            let report = app.compare(&left, &right)?;
            model.diff_paths = report
                .diff
                .modified
                .iter()
                .chain(report.diff.added.iter())
                .chain(report.diff.removed.iter())
                .cloned()
                .collect();
            model.diff_idx = 0;
            model.compare = Some(report);
            model.file_text.clear();
            model.scroll = 0;
            model.screen = Screen::Diff;
        }
        Command::LoadFile { left, right, path } => {
            model.file_text = app.file_diff(&left, &right, &path)?;
            model.scroll = 0;
        }
        Command::Recall { campaign, query } => {
            model.recall_hits = app.recall(&campaign, &query)?;
            model.recall_idx = 0;
            model.typing = false;
            model.screen = Screen::Recall;
        }
    }
    Ok(false)
}

fn io_err(err: io::Error) -> Error {
    coded(&IO_FAILURE, err.to_string()).ctx("op", "terminal")
}
