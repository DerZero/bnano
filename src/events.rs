use crate::app::App;
use crate::editor::SearchField;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

pub fn handle_event(app: &mut App, event: Event) {
    match event {
        Event::Key(key) => handle_key(app, key),
        _ => {}
    }
}

fn handle_key(app: &mut App, key: KeyEvent) {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('q') {
        app.should_quit = true;
        return;
    }

    if app.input_dialog_open {
        handle_input_dialog(app, key);
        return;
    }

    if app.current_tab().search_open {
        handle_search_mode(app, key);
        return;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('n') => { app.new_tab(); return; }
            KeyCode::Char('o') => { app.open_file_dialog(); return; }
            KeyCode::Char('s') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) { app.save_as_dialog(); } 
                else { app.save_current(); }
                return;
            }
            KeyCode::Char('w') => { app.close_tab(); return; }
            KeyCode::Char('f') => {
                app.current_tab_mut().search_open = true;
                app.current_tab_mut().search_field = SearchField::Query;
                app.current_tab_mut().search_cursor = app.current_tab().search_query.len();
                return;
            }
            KeyCode::Char('g') => {
                app.set_status("Go to line: not implemented yet");
                return;
            }
            KeyCode::Tab => { app.next_tab(); return; }
            _ => {}
        }
    }

    if key.modifiers.contains(KeyModifiers::SHIFT) && key.code == KeyCode::BackTab {
        app.prev_tab();
        return;
    }

    let tab = app.current_tab_mut();
    match key.code {
        KeyCode::Left => tab.move_left(),
        KeyCode::Right => tab.move_right(),
        KeyCode::Up => tab.move_up(),
        KeyCode::Down => tab.move_down(),
        KeyCode::Home => tab.move_home(),
        KeyCode::End => tab.move_end(),
        KeyCode::PageUp => tab.page_up(20),
        KeyCode::PageDown => tab.page_down(20),
        KeyCode::Enter => tab.insert_newline(),
        KeyCode::Backspace => tab.backspace(),
        KeyCode::Delete => tab.delete(),
        KeyCode::F(3) => {
            if key.modifiers.contains(KeyModifiers::SHIFT) { tab.find_previous(); } 
            else { tab.find_next(); }
        }
        KeyCode::Char(c) => { tab.insert_char(c); }
        _ => {}
    }
}

fn handle_search_mode(app: &mut App, key: KeyEvent) {
    let tab = app.current_tab_mut();
    let field = tab.search_field;

    if key.code == KeyCode::Esc {
        tab.search_open = false;
        return;
    }
    if key.code == KeyCode::Tab {
        tab.search_field = match field {
            SearchField::Query => SearchField::Replace,
            SearchField::Replace => SearchField::Query,
        };
        return;
    }
    if key.code == KeyCode::Enter {
        tab.find_next();
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('n') => { tab.find_next(); return; }
            KeyCode::Char('p') => { tab.find_previous(); return; }
            _ => {}
        }
    }

    // ИСПРАВЛЕНИЕ: Избегаем долгих изменяемых заимствований.
    // Вместо этого мы модифицируем поля напрямую и вызываем update_search() в конце, если нужно.
    let mut needs_search_update = false;

    match key.code {
        KeyCode::Left => {
            if tab.search_cursor > 0 {
                tab.search_cursor -= 1;
            }
        }
        KeyCode::Right => {
            let len = match field {
                SearchField::Query => tab.search_query.len(),
                SearchField::Replace => tab.replace_query.len(),
            };
            if tab.search_cursor < len {
                tab.search_cursor += 1;
            }
        }
        KeyCode::Backspace => {
            if tab.search_cursor > 0 {
                tab.search_cursor -= 1;
                if field == SearchField::Query {
                    tab.search_query.remove(tab.search_cursor);
                    needs_search_update = true;
                } else {
                    tab.replace_query.remove(tab.search_cursor);
                }
            }
        }
        KeyCode::Char(c) => {
            if field == SearchField::Query {
                tab.search_query.insert(tab.search_cursor, c);
                needs_search_update = true;
            } else {
                tab.replace_query.insert(tab.search_cursor, c);
            }
            tab.search_cursor += 1;
        }
        _ => {}
    }

    if needs_search_update {
        tab.update_search();
    }
}

fn handle_input_dialog(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => { app.input_dialog_open = false; }
        KeyCode::Enter => { app.confirm_dialog(); }
        KeyCode::Left => {
            if app.input_dialog_cursor > 0 { app.input_dialog_cursor -= 1; }
        }
        KeyCode::Right => {
            if app.input_dialog_cursor < app.input_dialog_value.len() { app.input_dialog_cursor += 1; }
        }
        KeyCode::Home => { app.input_dialog_cursor = 0; }
        KeyCode::End => { app.input_dialog_cursor = app.input_dialog_value.len(); }
        KeyCode::Backspace => {
            if app.input_dialog_cursor > 0 {
                app.input_dialog_cursor -= 1;
                app.input_dialog_value.remove(app.input_dialog_cursor);
            }
        }
        KeyCode::Char(c) => {
            app.input_dialog_value.insert(app.input_dialog_cursor, c);
            app.input_dialog_cursor += 1;
        }
        _ => {}
    }
}