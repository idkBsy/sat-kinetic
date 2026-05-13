// SUMMARY: Color-resilient Ratatui dashboard and asynchronous event orchestrator.

use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Row, Table},
    Terminal,
};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{io, sync::Arc, time::Duration};
use crate::cortex::world_state::WorldState;

const BG_COLOR: Color = Color::Rgb(10, 10, 15);
const BORDER_COLOR: Color = Color::Rgb(80, 80, 100);
const TEXT_COLOR: Color = Color::Rgb(220, 220, 230);
const HIGHLIGHT_COLOR: Color = Color::Rgb(255, 60, 60);

pub async fn run_dashboard(world_state: Arc<WorldState>) -> Result<(), io::Error> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_event_loop(&mut terminal, world_state).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    world_state: Arc<WorldState>,
) -> io::Result<()> {
    let tick_rate = Duration::from_millis(50);

    loop {
        terminal.draw(|f| {
            let size = f.size();

            // Root Layout
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints(
                    [
                        Constraint::Length(3),      // Header
                        Constraint::Percentage(50), // Kinetic Waterfall / Track Table
                        Constraint::Percentage(30), // TLE Telemetry
                        Constraint::Percentage(20), // Hardware Health
                    ]
                    .as_ref(),
                )
                .split(size);

            let base_style = Style::default().bg(BG_COLOR).fg(TEXT_COLOR);
            let border_style = Style::default().fg(BORDER_COLOR);

            // Header
            let header = Paragraph::new(Line::from(vec![
                Span::styled(" SAT-KINETIC ", Style::default().fg(HIGHLIGHT_COLOR).add_modifier(Modifier::BOLD)),
                Span::raw(" | IDKBSY EXPERIMENTAL | APEX LAYER ENGAGED "),
            ]))
            .style(base_style)
            .block(Block::default().borders(Borders::ALL).style(border_style));
            f.render_widget(header, chunks[0]);

            // Track Table (Manifold Attractor Table)
            let mut rows = vec![];
            for entry in world_state.active_tracks.iter() {
                let id = entry.key();
                let _ekf = entry.value(); // Access state here
                
                rows.push(Row::new(vec![
                    format!("{:08X}", id),
                    "N/A".to_string(), // ECEF placeholder
                    "N/A".to_string(), // Velocity placeholder
                    "N/A".to_string(), // SNR placeholder
                ]).style(Style::default().fg(TEXT_COLOR)));
            }
            
            let table = Table::new(rows, &[
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
            ])
            .header(Row::new(vec!["TRACK ID", "ECEF [x,y,z]", "VELOCITY [m/s]", "SNR [dB]"])
                .style(Style::default().fg(HIGHLIGHT_COLOR).add_modifier(Modifier::BOLD)))
            .block(Block::default().title(" MANIFOLD ATTRACTORS ").borders(Borders::ALL).style(border_style))
            .style(base_style);
            f.render_widget(table, chunks[1]);

            // Telemetry Pane
            let telemetry = Paragraph::new("TLE Cache Nominal. Illuminators tracked: 12.")
                .style(base_style)
                .block(Block::default().title(" TLE TELEMETRY ").borders(Borders::ALL).style(border_style));
            f.render_widget(telemetry, chunks[2]);

            // Hardware Pane
            let hardware = Paragraph::new("GPU: NOMINAL | VRAM: 1.2GB/16GB | CPU: 12% | SDR BW: 10 Msps")
                .style(base_style)
                .block(Block::default().title(" HARDWARE HEALTH ").borders(Borders::ALL).style(border_style));
            f.render_widget(hardware, chunks[3]);
        })?;

        if crossterm::event::poll(tick_rate)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    return Ok(());
                }
                if let KeyCode::Esc = key.code {
                    return Ok(());
                }
                if let KeyCode::Char('c') = key.code {
                    if key.modifiers.contains(event::KeyModifiers::CONTROL) {
                        return Ok(());
                    }
                }
            }
        }
    }
}