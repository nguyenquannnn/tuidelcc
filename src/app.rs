use std::sync::{Arc, Mutex};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;
use tokio::sync::mpsc;

use crate::{
    event::{Event, EventHandler},
    scheduler::{SchedulerCommand, SchedulerStatus, spawn_scheduler},
};

#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub events: EventHandler,
    pub code: Arc<Mutex<String>>,
    pub cursor: usize,
    pub scheduler_status: Arc<Mutex<SchedulerStatus>>,
    scheduler_tx: mpsc::UnboundedSender<SchedulerCommand>,
}

impl App {
    pub fn new() -> Self {
        let (scheduler_tx, scheduler_rx) = mpsc::unbounded_channel();
        let scheduler_status = Arc::new(Mutex::new(SchedulerStatus::default()));
        spawn_scheduler(scheduler_rx, scheduler_status.clone());

        Self {
            running: true,
            events: EventHandler::new(),
            code: Arc::new(Mutex::new("s(\"bd sd\")".to_string())),
            cursor: 10,
            scheduler_status,
            scheduler_tx,
        }
    }

    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.push_code_to_scheduler().await;

        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => {}
                Event::Crossterm(event) => {
                    if let crossterm::event::Event::Key(key_event) = event
                        && key_event.kind == crossterm::event::KeyEventKind::Press
                    {
                        self.handle_key_events(key_event).await?;
                    }
                }
            }
        }

        Ok(())
    }

    async fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.running = false,
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.running = false
            }
            KeyCode::Enter => {
                self.insert_char('\n').await;
            }
            KeyCode::Backspace => {
                self.backspace().await;
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
            }
            KeyCode::Right => {
                let len = self.code.lock().expect("code mutex poisoned").len();
                self.cursor = (self.cursor + 1).min(len);
            }
            KeyCode::Char('p') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.push_code_to_scheduler().await;
            }
            KeyCode::Char(ch) => {
                self.insert_char(ch).await;
            }
            _ => {}
        }
        Ok(())
    }

    async fn insert_char(&mut self, ch: char) {
        let mut code = self.code.lock().expect("code mutex poisoned");
        if self.cursor > code.len() {
            self.cursor = code.len();
        }
        code.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
    }

    async fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let mut code = self.code.lock().expect("code mutex poisoned");
        if self.cursor <= code.len() {
            self.cursor -= 1;
            code.remove(self.cursor);
        }
    }

    async fn push_code_to_scheduler(&self) {
        let code = self.code.lock().expect("code mutex poisoned").clone();
        let _ = self.scheduler_tx.send(SchedulerCommand::UpdateCode(code));
    }
}
