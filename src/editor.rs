use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchField {
    Query,
    Replace,
}

pub struct EditorTab {
    pub path: Option<PathBuf>,
    pub lines: Vec<String>,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub scroll_row: usize,
    pub scroll_col: usize,
    pub modified: bool,

    pub search_open: bool,
    pub search_query: String,
    pub replace_query: String,
    pub search_cursor: usize,
    pub search_field: SearchField,
    pub matches: Vec<(usize, usize)>,
    pub current_match: Option<usize>,
}

impl EditorTab {
    pub fn new() -> Self {
        Self {
            path: None,
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            modified: false,
            search_open: false,
            search_query: String::new(),
            replace_query: String::new(),
            search_cursor: 0,
            search_field: SearchField::Query,
            matches: Vec::new(),
            current_match: None,
        }
    }

    pub fn from_file(path: &Path) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;
        let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Ok(Self {
            path: Some(path.to_path_buf()),
            lines,
            cursor_row: 0,
            cursor_col: 0,
            scroll_row: 0,
            scroll_col: 0,
            modified: false,
            search_open: false,
            search_query: String::new(),
            replace_query: String::new(),
            search_cursor: 0,
            search_field: SearchField::Query,
            matches: Vec::new(),
            current_match: None,
        })
    }

    pub fn display_name(&self) -> String {
        match &self.path {
            Some(p) => p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "untitled".to_string()),
            None => "[new]".to_string(),
        }
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        match &self.path {
            Some(p) => {
                let content = self.lines.join("\n");
                fs::write(p, content)?;
                self.modified = false;
                Ok(())
            }
            None => Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "No file path",
            )),
        }
    }

    pub fn save_as(&mut self, path: &Path) -> std::io::Result<()> {
        let content = self.lines.join("\n");
        fs::write(path, content)?;
        self.path = Some(path.to_path_buf());
        self.modified = false;
        Ok(())
    }

    pub fn current_line(&self) -> &str {
        &self.lines[self.cursor_row]
    }

    pub fn current_line_len(&self) -> usize {
        self.current_line().chars().count()
    }

    pub fn clamp_cursor_col(&mut self) {
        let len = self.current_line_len();
        if self.cursor_col > len {
            self.cursor_col = len;
        }
    }

    // -------------------------------------------------------------------------
    // Навигация
    // -------------------------------------------------------------------------

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.current_line_len();
        }
    }

    pub fn move_right(&mut self) {
        let len = self.current_line_len();
        if self.cursor_col < len {
            self.cursor_col += 1;
        } else if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.cursor_col = 0;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.clamp_cursor_col();
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.clamp_cursor_col();
        }
    }

    pub fn move_home(&mut self) {
        self.cursor_col = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor_col = self.current_line_len();
    }

    pub fn page_up(&mut self, page_size: usize) {
        self.cursor_row = self.cursor_row.saturating_sub(page_size);
        self.clamp_cursor_col();
    }

    pub fn page_down(&mut self, page_size: usize) {
        self.cursor_row = (self.cursor_row + page_size).min(self.lines.len().saturating_sub(1));
        self.clamp_cursor_col();
    }

    // -------------------------------------------------------------------------
    // Редактирование
    // -------------------------------------------------------------------------

    pub fn insert_char(&mut self, c: char) {
        let line = &mut self.lines[self.cursor_row];
        let byte_pos = line
            .char_indices()
            .nth(self.cursor_col)
            .map(|(i, _)| i)
            .unwrap_or(line.len());
        line.insert(byte_pos, c);
        self.cursor_col += 1;
        self.modified = true;
    }

    pub fn insert_newline(&mut self) {
        let line = &self.lines[self.cursor_row];
        let byte_pos = line
            .char_indices()
            .nth(self.cursor_col)
            .map(|(i, _)| i)
            .unwrap_or(line.len());
        let rest = line[byte_pos..].to_string();
        self.lines[self.cursor_row].truncate(byte_pos);
        self.cursor_row += 1;
        self.lines.insert(self.cursor_row, rest);
        self.cursor_col = 0;
        self.modified = true;
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            let line = &mut self.lines[self.cursor_row];
            let byte_pos = line
                .char_indices()
                .nth(self.cursor_col - 1)
                .map(|(i, _)| i)
                .unwrap();
            line.remove(byte_pos);
            self.cursor_col -= 1;
            self.modified = true;
        } else if self.cursor_row > 0 {
            let current = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].chars().count();
            self.lines[self.cursor_row].push_str(&current);
            self.modified = true;
        }
    }

    pub fn delete(&mut self) {
        let len = self.current_line_len();
        if self.cursor_col < len {
            let line = &mut self.lines[self.cursor_row];
            let byte_pos = line
                .char_indices()
                .nth(self.cursor_col)
                .map(|(i, _)| i)
                .unwrap();
            line.remove(byte_pos);
            self.modified = true;
        } else if self.cursor_row + 1 < self.lines.len() {
            let next = self.lines.remove(self.cursor_row + 1);
            self.lines[self.cursor_row].push_str(&next);
            self.modified = true;
        }
    }

    // -------------------------------------------------------------------------
    // Вставка из буфера обмена
    // -------------------------------------------------------------------------

    pub fn paste(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }

        let lines: Vec<&str> = text.lines().collect();

        if lines.len() == 1 {
            let line = &mut self.lines[self.cursor_row];
            let byte_pos = line
                .char_indices()
                .nth(self.cursor_col)
                .map(|(i, _)| i)
                .unwrap_or(line.len());
            line.insert_str(byte_pos, text);
            self.cursor_col += text.chars().count();
        } else {
            let current_line = &self.lines[self.cursor_row];
            let byte_pos = current_line
                .char_indices()
                .nth(self.cursor_col)
                .map(|(i, _)| i)
                .unwrap_or(current_line.len());

            let before = current_line[..byte_pos].to_string();
            let after = current_line[byte_pos..].to_string();

            let mut new_lines = Vec::new();
            new_lines.push(before + lines[0]);

            for line in &lines[1..lines.len().saturating_sub(1)] {
                new_lines.push(line.to_string());
            }

            new_lines.push(lines.last().unwrap_or(&"").to_string() + &after);

            self.lines.remove(self.cursor_row);
            for (i, line) in new_lines.into_iter().enumerate() {
                self.lines.insert(self.cursor_row + i, line);
            }

            self.cursor_row += lines.len() - 1;
            self.cursor_col = lines.last().unwrap_or(&"").chars().count();
        }

        self.modified = true;
    }

    // -------------------------------------------------------------------------
    // Прокрутка
    // -------------------------------------------------------------------------

    pub fn update_scroll(&mut self, height: usize, width: usize) {
        let editor_height = height.saturating_sub(4);
        if self.cursor_row < self.scroll_row {
            self.scroll_row = self.cursor_row;
        }
        if self.cursor_row >= self.scroll_row + editor_height {
            self.scroll_row = self.cursor_row + 1 - editor_height;
        }
        if self.cursor_col < self.scroll_col {
            self.scroll_col = self.cursor_col;
        }
        let editor_width = width.saturating_sub(8);
        if self.cursor_col >= self.scroll_col + editor_width {
            self.scroll_col = self.cursor_col + 1 - editor_width;
        }
    }

    // -------------------------------------------------------------------------
    // Поиск
    // -------------------------------------------------------------------------

    pub fn update_search(&mut self) {
        self.matches.clear();
        self.current_match = None;
        if self.search_query.is_empty() {
            return;
        }
        for (row, line) in self.lines.iter().enumerate() {
            let mut start = 0;
            while let Some(pos) = line[start..].find(&self.search_query) {
                let abs_col = start + pos;
                self.matches.push((row, abs_col));
                start = abs_col + self.search_query.len();
                if start >= line.len() {
                    break;
                }
            }
        }
        if !self.matches.is_empty() {
            self.current_match = Some(0);
            self.jump_to_current_match();
        }
    }

    pub fn find_next(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let current = self.current_match.unwrap_or(0);
        self.current_match = Some((current + 1) % self.matches.len());
        self.jump_to_current_match();
    }

    pub fn find_previous(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let current = self.current_match.unwrap_or(0);
        self.current_match = Some(if current == 0 {
            self.matches.len() - 1
        } else {
            current - 1
        });
        self.jump_to_current_match();
    }

    fn jump_to_current_match(&mut self) {
        if let Some(idx) = self.current_match {
            if let Some(&(row, col)) = self.matches.get(idx) {
                self.cursor_row = row;
                self.cursor_col = col;
            }
        }
    }

    pub fn replace_current(&mut self) -> bool {
        if let Some(idx) = self.current_match {
            if let Some(&(row, col)) = self.matches.get(idx) {
                let len = self.search_query.len();
                let line = &mut self.lines[row];
                let byte_start = line
                    .char_indices()
                    .nth(col)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                let byte_end = line
                    .char_indices()
                    .nth(col + len)
                    .map(|(i, _)| i)
                    .unwrap_or(line.len());
                line.replace_range(byte_start..byte_end, &self.replace_query);
                self.modified = true;
                self.update_search();
                return true;
            }
        }
        false
    }

    pub fn replace_all(&mut self) -> usize {
        if self.search_query.is_empty() {
            return 0;
        }
        let count = self.matches.len();
        for line in &mut self.lines {
            *line = line.replace(&self.search_query, &self.replace_query);
        }
        self.modified = true;
        self.update_search();
        count
    }
}
