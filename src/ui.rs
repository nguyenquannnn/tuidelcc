use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::{Block, Borders, Paragraph, Widget, Wrap},
};

use crate::app::App;

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::vertical([
            Constraint::Min(6),
            Constraint::Length(4),
            Constraint::Length(3),
        ])
        .split(area);

        let code = self.code.lock().expect("code mutex poisoned").clone();
        let status = self
            .scheduler_status
            .lock()
            .expect("scheduler status mutex poisoned")
            .clone();

        let editor = Paragraph::new(code)
            .block(
                Block::default()
                    .title("Strudel Editor")
                    .borders(Borders::ALL),
            )
            .wrap(Wrap { trim: false });
        editor.render(chunks[0], buf);

        let mut status_lines = vec![Line::from(format!(
            "Compiled: {} | Scheduler tick: {}ms",
            status.compiled, status.last_tick_ms
        ))];
        if let Some(err) = status.last_error {
            status_lines.push(Line::from(format!("Last error: {err}")).red());
        } else {
            status_lines.push(Line::from("Last error: none").green());
        }

        let status_widget = Paragraph::new(Text::from(status_lines)).block(
            Block::default()
                .title("Engine Status")
                .borders(Borders::ALL),
        );
        status_widget.render(chunks[1], buf);

        let hints = Paragraph::new("Type to edit. Ctrl-P compile/play. q or Esc quit.")
            .fg(Color::Cyan)
            .block(Block::default().title("Controls").borders(Borders::ALL));
        hints.render(chunks[2], buf);
    }
}
