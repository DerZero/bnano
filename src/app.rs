use crate::editor::EditorTab;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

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

    // Контекстное меню
    pub context_menu_open: bool,
    pub context_menu_x: u16,
    pub context_menu_y: u16,
    pub context_menu_items: Vec<String>,
    pub context_menu_selected: Option<usize>,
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
            context_menu_open: false,
            context_menu_x: 0,
            context_menu_y: 0,
            context_menu_items: vec![
                "Copy".to_string(),
                "Paste".to_string(),
                "Cut".to_string(),
            ],
            context_menu_selected: None,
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
            self.active_tab = if self.active_tab == 0 {
                self.tabs.len() - 1
            } else {
                self.active_tab - 1
            };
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
        self.input_dialog_value = if default == "[new]" {
            String::new()
        } else {
            default
        };
        self.input_dialog_cursor = self.input_dialog_value.len();
        self.input_dialog_mode = InputDialogMode::SaveAs;
    }

    pub fn confirm_dialog(&mut self) {
        let path_str = self.input_dialog_value.trim().to_string();
        self.input_dialog_open = false;
        if path_str.is_empty() {
            return;
        }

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

    // -------------------------------------------------------------------------
    // Контекстное меню
    // -------------------------------------------------------------------------

    pub fn open_context_menu(&mut self, x: u16, y: u16) {
        self.context_menu_open = true;
        self.context_menu_x = x;
        self.context_menu_y = y;
        self.context_menu_selected = None;
    }

    pub fn close_context_menu(&mut self) {
        self.context_menu_open = false;
        self.context_menu_selected = None;
    }

    pub fn execute_context_action(&mut self, action_index: usize) {
        match action_index {
            0 => self.copy_to_clipboard(),
            1 => self.paste_from_clipboard(),
            2 => self.cut_to_clipboard(),
            _ => {}
        }
        self.close_context_menu();
    }

    pub fn copy_to_clipboard(&mut self) {
        let text = if self.current_tab().cursor_row < self.current_tab().lines.len() {
            self.current_tab().lines[self.current_tab().cursor_row].clone()
        } else {
            return;
        };

        set_clipboard_content(&text);
        self.set_status("Copied to clipboard");
    }

    pub fn paste_from_clipboard(&mut self) {
        if let Some(text) = get_clipboard_content() {
            self.current_tab_mut().paste(&text);
            self.set_status("Pasted from clipboard");
        } else {
            self.set_status("Clipboard is empty or unavailable");
        }
    }

    pub fn cut_to_clipboard(&mut self) {
        let tab = self.current_tab();
        if tab.cursor_row >= tab.lines.len() {
            return;
        }

        let text = tab.lines[tab.cursor_row].clone();
        set_clipboard_content(&text);

        let tab = self.current_tab_mut();
        tab.lines.remove(tab.cursor_row);
        if tab.lines.is_empty() {
            tab.lines.push(String::new());
        }
        if tab.cursor_row >= tab.lines.len() {
            tab.cursor_row = tab.lines.len() - 1;
        }
        tab.cursor_col = 0;
        tab.modified = true;

        self.set_status("Cut to clipboard");
    }
}

// -------------------------------------------------------------------------
// Буфер обмена
// -------------------------------------------------------------------------

pub fn set_clipboard_content(text: &str) {
    // wl-copy (Wayland)
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
        return;
    }

    // xclip (X11)
    if let Ok(mut child) = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
        return;
    }

    // xsel
    if let Ok(mut child) = Command::new("xsel")
        .args(["--clipboard", "--input"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

pub fn get_clipboard_content() -> Option<String> {
    // wl-paste (Wayland)
    if let Ok(output) = Command::new("wl-paste").arg("--no-newline").output() {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).to_string();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }

    // xclip (X11)
    if let Ok(output) = Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).to_string();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }

    // xsel
    if let Ok(output) = Command::new("xsel")
        .args(["--clipboard", "--output"])
        .output()
    {
        if output.status.success() {
            let text = String::from_utf8_lossy(&output.stdout).to_string();
            if !text.is_empty() {
                return Some(text);
            }
        }
    }

    None
}

// -------------------------------------------------------------------------
// Утилиты
// -------------------------------------------------------------------------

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
