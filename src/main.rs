use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
};
use std::io;
use std::path::PathBuf;

struct App {
    files: Vec<FileItem>,
    selected: usize,
    total_size: u64,
}

struct FileItem {
    path: String,
    size: u64,
    size_readable: String,
}

impl App {
    fn new(paths: Vec<String>) -> io::Result<Self> {
        let mut files = Vec::new();
        let mut total_size = 0;

        for path in paths {
            let pb = PathBuf::from(&path);

            if pb.is_file() {
                if let Ok(metadata) = std::fs::metadata(&pb) {
                    let size = metadata.len();
                    total_size += size;
                    files.push(FileItem {
                        path: path.clone(),
                        size,
                        size_readable: Self::format_size(size),
                    });
                }
            } else if pb.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&pb) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_file() {
                            if let Ok(metadata) = path.metadata() {
                                let size = metadata.len();
                                total_size += size;
                                files.push(FileItem {
                                    path: path.to_string_lossy().to_string(),
                                    size,
                                    size_readable: Self::format_size(size),
                                });
                            }
                        }
                    }
                }
            } else {
                eprintln!("⚠️ Lewati: {path} (bukan file atau direktori)");
            }
        }

        files.sort_by(|a, b| b.size.cmp(&a.size));

        Ok(App {
            files,
            selected: 0,
            total_size,
        })
    }

    fn format_size(bytes: u64) -> String {
        const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;
        while size >= 1024.0 && unit_index < 4 {
            size /= 1024.0;
            unit_index += 1;
        }

        let formatted = if size < 10.0 {
            format!("{size:.1}")
        } else {
            format!("{size:.0}")
        }
        .trim_end_matches(".0")
        .to_string();
        format!("{} {}", formatted, UNITS[unit_index])
    }
}

pub fn main() -> Result<(), io::Error> {
    let args: Vec<String> = std::env::args().collect();

    let input_paths: Vec<String> = if args.len() > 1 {
        args[1..].to_vec()
    } else {
        vec![".".to_string()]
    };

    let mut app = App::new(input_paths)?;

    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    stdout.execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| {
            let area = f.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([Constraint::Min(2), Constraint::Length(3)].as_ref())
                .split(area);

            let items: Vec<ListItem> = app
                .files
                .iter()
                .enumerate()
                .map(|(i, file)| {
                    let style = if i == app.selected {
                        Style::default().bg(Color::Yellow).fg(Color::Black)
                    } else {
                        Style::default().fg(Color::White)
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(&file.path, style),
                        Span::raw(" "),
                        Span::styled(&file.size_readable, style),
                    ]))
                })
                .collect();

            let list = List::new(items).block(
                Block::default()
                    .title("📁 File Sizes")
                    .borders(Borders::ALL),
            );
            f.render_widget(list, chunks[0]);

            let total_text = format!(
                "Total: {} dari {} file",
                App::format_size(app.total_size),
                app.files.len()
            );
            let footer = Paragraph::new(Span::styled(total_text, Style::default().fg(Color::Cyan)))
                .block(Block::default().borders(Borders::ALL));
            f.render_widget(footer, chunks[1]);
        })?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Up => {
                    if app.selected > 0 {
                        app.selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if app.selected < app.files.len().saturating_sub(1) {
                        app.selected += 1;
                    }
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    Ok(())
}

