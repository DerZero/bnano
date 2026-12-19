use crate::editor::EditorTab;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputDialogMode {
    Open,
    SaveAs,
}

pub struct App {
    pub tabs: Vec<EditorTab>,
    pub active_tab: usize,
    pub should_quit: bool,
    pub status_message: Option<String>,

    pub input_dialog_open: bool,
    pub input_dialog_title: String,
    pub input_dialog_value: String,
    pub input_dialog_cursor: usize,
    pub input_dialog_mode: InputDialogMode,
}

impl App {
    pub fn new() -> Self {
        Self {
            tabs: vec![EditorTab::new()],
            active_tab: 0,
            should_quit: false,
            status_message: None,
            input_dialog_open: false,
            input_dialog_title: String::new(),
            input_dialog_value: String::new(),
            input_dialog_cursor: 0,
            input_dialog_mode: InputDialogMode::Open,
        }
    }

    pub fn current_tab(&self) -> &EditorTab {
        &self.tabs[self.active_tab]
    }

    pub fn current_tab_mut(&mut self) -> &mut EditorTab {
        &mut self.tabs[self.active_tab]
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn new_tab(&mut self) {
        self.tabs.push(EditorTab::new());
        self.active_tab = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self) {
        if self.tabs.len() == 1 {
            self.tabs[0] = EditorTab::new();
        } else {
            self.tabs.remove(self.active_tab);
            if self.active_tab >= self.tabs.len() {
                self.active_tab = self.tabs.len() - 1;
            }
        }
    }

    pub fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
        }
    }

    pub fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active_tab = if self.active_tab == 0 { self.tabs.len() - 1 } else { self.active_tab - 1 };
        }
    }

    pub fn open_file_dialog(&mut self) {
        self.input_dialog_open = true;
        self.input_dialog_title = "Open file: ".to_string();
        self.input_dialog_value = String::new();
        self.input_dialog_cursor = 0;
        self.input_dialog_mode = InputDialogMode::Open;
    }

    pub fn save_as_dialog(&mut self) {
        let default = self.current_tab().display_name();
        self.input_dialog_open = true;
        self.input_dialog_title = "Save as: ".to_string();
        self.input_dialog_value = if default == "[new]" { String::new() } else { default };
        self.input_dialog_cursor = self.input_dialog_value.len();
        self.input_dialog_mode = InputDialogMode::SaveAs;
    }

    pub fn confirm_dialog(&mut self) {
        let path_str = self.input_dialog_value.trim().to_string();
        self.input_dialog_open = false;
        if path_str.is_empty() { return; }
        
        let path = PathBuf::from(shellexpand_tilde(&path_str));

        match self.input_dialog_mode {
            InputDialogMode::Open => match EditorTab::from_file(&path) {
                Ok(tab) => {
                    self.tabs.push(tab);
                    self.active_tab = self.tabs.len() - 1;
                    self.set_status(format!("Opened: {}", path.display()));
                }
                Err(e) => self.set_status(format!("Error: {}", e)),
            },
            InputDialogMode::SaveAs => match self.current_tab_mut().save_as(&path) {
                Ok(()) => self.set_status(format!("Saved: {}", path.display())),
                Err(e) => self.set_status(format!("Error: {}", e)),
            },
        }
    }

    pub fn save_current(&mut self) {
        if self.current_tab().path.is_none() {
            self.save_as_dialog();
            return;
        }
        match self.current_tab_mut().save() {
            Ok(()) => {
                let name = self.current_tab().display_name();
                self.set_status(format!("Saved: {}", name));
            }
            Err(e) => self.set_status(format!("Error: {}", e)),
        }
    }
}

fn shellexpand_tilde(s: &str) -> String {
    if s == "~" {
        return dirs_home().unwrap_or_else(|| "~".to_string());
    }
    if let Some(rest) = s.strip_prefix("~/") {
        if let Some(home) = dirs_home() {
            return format!("{}/{}", home, rest);
        }
    }
    s.to_string()
}

fn dirs_home() -> Option<String> {
    std::env::var("HOME").ok()
}