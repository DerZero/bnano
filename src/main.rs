mod app;
mod editor;
mod events;
mod ui;

use app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use std::time::Duration;

fn main() -> Result<(), io::Error> {
    let args: Vec<String> = std::env::args().collect();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    if args.len() > 1 {
        for (i, path_str) in args[1..].iter().enumerate() {
            let path = std::path::PathBuf::from(path_str);
            match editor::EditorTab::from_file(&path) {
                Ok(tab) => {
                    if i == 0 {
                        app.tabs[0] = tab;
                    } else {
                        app.tabs.push(tab);
                    }
                }
                Err(e) => {
                    app.set_status(format!("Error opening {}: {}", path.display(), e));
                }
            }
        }
    }

    let result = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(Duration::from_millis(50))? {
            let ev = event::read()?;
            events::handle_event(app, ev);
        }

        if app.should_quit {
            return Ok(());
        }
    }
}
