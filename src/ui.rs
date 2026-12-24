use crate::app::App;
use crate::editor::SearchField;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Tabs, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

pub fn draw(f: &mut Frame, app: &mut App) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .split(size);

    draw_tabs(f, app, chunks[0]);
    draw_editor(f, app, chunks[1]);
    draw_status_bar(f, app, chunks[2]);

    if app.current_tab().search_open {
        draw_search_bar(f, app, size);
    }
    if app.input_dialog_open {
        draw_input_dialog(f, app, size);
    }

    // Контекстное меню рисуем поверх всего
    draw_context_menu(f, app);
}

fn draw_tabs(f: &mut Frame, app: &mut App, area: Rect) {
    let titles: Vec<Line> = app
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let marker = if tab.modified { "● " } else { "  " };
            let name = tab.display_name();
            let text = format!("{}{}", marker, name);
            let style = if i == app.active_tab {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            Line::from(Span::styled(text, style))
        })
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" bnano — Ctrl+O:Open  Ctrl+S:Save  Ctrl+N:New  Ctrl+Q:Quit "),
        )
        .select(app.active_tab)
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, area);
}

fn draw_editor(f: &mut Frame, app: &mut App, area: Rect) {
    let tab = app.current_tab_mut();
    let height = area.height as usize;
    let width = area.width as usize;
    tab.update_scroll(height, width);

    let visible_lines = height.saturating_sub(0);
    let gutter_width = 5;

    let mut lines: Vec<Line> = Vec::with_capacity(visible_lines);
    let start_row = tab.scroll_row;
    let end_row = (start_row + visible_lines).min(tab.lines.len());

    for row in start_row..end_row {
        let line_num = format!("{:>4}", row + 1);
        let line_text = &tab.lines[row];

        let visible_text: String = line_text
            .chars()
            .skip(tab.scroll_col)
            .take(width.saturating_sub(gutter_width + 1))
            .collect();

        let mut spans: Vec<Span> = Vec::new();
        spans.push(Span::styled(
            format!("{}│", line_num),
            Style::default().fg(Color::DarkGray),
        ));

        if !tab.search_query.is_empty() && !tab.matches.is_empty() {
            let mut last_end = 0;
            for (m_row, m_col) in &tab.matches {
                if *m_row != row {
                    continue;
                }
                let rel_col = m_col.saturating_sub(tab.scroll_col);
                let match_len = tab.search_query.chars().count();
                if rel_col >= width.saturating_sub(gutter_width + 1) {
                    continue;
                }

                let before: String = visible_text
                    .chars()
                    .skip(last_end)
                    .take(rel_col.saturating_sub(last_end))
                    .collect();
                if !before.is_empty() {
                    spans.push(Span::raw(before));
                }

                let matched: String = visible_text
                    .chars()
                    .skip(rel_col)
                    .take(match_len)
                    .collect();
                let is_current = tab
                    .current_match
                    .map(|idx| tab.matches[idx] == (*m_row, *m_col))
                    .unwrap_or(false);
                let style = if is_current {
                    Style::default()
                        .bg(Color::Yellow)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                        .bg(Color::Rgb(180, 140, 40))
                        .fg(Color::Black)
                };
                spans.push(Span::styled(matched, style));
                last_end = rel_col + match_len;
            }
            let rest: String = visible_text.chars().skip(last_end).collect();
            if !rest.is_empty() {
                spans.push(Span::raw(rest));
            }
        } else {
            spans.push(Span::raw(visible_text));
        }
        lines.push(Line::from(spans));
    }

    while lines.len() < visible_lines {
        let row = start_row + lines.len();
        let line_num = format!("{:>4}", row + 1);
        lines.push(Line::from(Span::styled(
            format!("{}│", line_num),
            Style::default().fg(Color::DarkGray),
        )));
    }

    let editor = Paragraph::new(lines)
        .block(Block::default().borders(Borders::NONE))
        .wrap(Wrap { trim: false });
    f.render_widget(editor, area);

    let tab = app.current_tab();
    let cursor_row = tab.cursor_row.saturating_sub(tab.scroll_row);
    let cursor_col = tab.cursor_col.saturating_sub(tab.scroll_col);
    let cursor_x = area.x + gutter_width as u16 + cursor_col as u16;
    let cursor_y = area.y + cursor_row as u16;
    if cursor_x < area.right() && cursor_y < area.bottom() {
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_status_bar(f: &mut Frame, app: &mut App, area: Rect) {
    let tab = app.current_tab();
    let line_count = tab.lines.len();
    let char_count: usize = tab.lines.iter().map(|l| l.chars().count()).sum();
    let modified = if tab.modified { " [MOD]" } else { "" };

    let left = format!(
        " Ln {}, Col {} | {} lines, {} chars{}",
        tab.cursor_row + 1,
        tab.cursor_col + 1,
        line_count,
        char_count,
        modified
    );

    let right = match &tab.path {
        Some(p) => p.display().to_string(),
        None => "[new file]".to_string(),
    };

    let status_msg = app.status_message.as_deref().unwrap_or("");

    let total_width = area.width as usize;
    let left_width = left.width();
    let right_width = right.width();
    let msg_width = status_msg.width();

    let padding = total_width.saturating_sub(left_width + right_width + msg_width + 2);
    let status_line = format!("{}{}{}  {}", left, " ".repeat(padding), status_msg, right);

    let status = Paragraph::new(status_line).style(
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    f.render_widget(status, area);
}

fn draw_search_bar(f: &mut Frame, app: &mut App, area: Rect) {
    let search_area = Rect {
        x: area.x,
        y: area.y + 3,
        width: area.width,
        height: 1,
    };

    let tab = app.current_tab();
    let matches_info = if !tab.search_query.is_empty() {
        if let Some(idx) = tab.current_match {
            format!(" [{}/{}]", idx + 1, tab.matches.len())
        } else {
            format!(" [0/{}]", tab.matches.len())
        }
    } else {
        String::new()
    };

    let query_style = if tab.search_field == SearchField::Query {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };
    let replace_style = if tab.search_field == SearchField::Replace {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Gray)
    };

    let line = Line::from(vec![
        Span::styled(" Find: ", Style::default().fg(Color::Cyan)),
        Span::styled(&tab.search_query, query_style),
        Span::raw("  Replace: "),
        Span::styled(&tab.replace_query, replace_style),
        Span::styled(matches_info, Style::default().fg(Color::Green)),
        Span::styled(
            "  [Tab:switch  Enter:next  Esc:close]",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let search_bar = Paragraph::new(line).style(Style::default().bg(Color::Rgb(40, 40, 60)));
    f.render_widget(search_bar, search_area);

    let (cursor_x, cursor_y) = match tab.search_field {
        SearchField::Query => {
            let prefix = " Find: ";
            (
                search_area.x + prefix.width() as u16 + tab.search_cursor as u16,
                search_area.y,
            )
        }
        SearchField::Replace => {
            let prefix = " Find: ";
            let mid = "  Replace: ";
            (
                search_area.x
                    + (prefix.width() + tab.search_query.width() + mid.width()) as u16
                    + tab.search_cursor as u16,
                search_area.y,
            )
        }
    };
    if cursor_x < search_area.right() {
        f.set_cursor_position((cursor_x, cursor_y));
    }
}

fn draw_input_dialog(f: &mut Frame, app: &mut App, area: Rect) {
    let width = 60.min(area.width.saturating_sub(4));
    let height = 3;
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + area.height / 2;
    let dialog_area = Rect::new(x, y, width, height);

    f.render_widget(Clear, dialog_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(app.input_dialog_title.clone())
        .style(Style::default().bg(Color::Black).fg(Color::White));
    f.render_widget(block, dialog_area);

    let text_area = Rect {
        x: dialog_area.x + 1,
        y: dialog_area.y + 1,
        width: dialog_area.width.saturating_sub(2),
        height: 1,
    };

    let text = Paragraph::new(app.input_dialog_value.as_str());
    f.render_widget(text, text_area);

    let cursor_x = text_area.x + app.input_dialog_cursor as u16;
    let cursor_y = text_area.y;
    f.set_cursor_position((cursor_x, cursor_y));
}

// -------------------------------------------------------------------------
// Контекстное меню
// -------------------------------------------------------------------------

fn draw_context_menu(f: &mut Frame, app: &App) {
    if !app.context_menu_open {
        return;
    }

    let menu_x = app.context_menu_x;
    let menu_y = app.context_menu_y;
    let menu_width: u16 = 20;
    let menu_height: u16 = app.context_menu_items.len() as u16 + 2;

    // Ограничиваем позицию меню, чтобы оно не выходило за экран
    let area_width = f.area().width;
    let area_height = f.area().height;
    let clamped_x = menu_x.min(area_width.saturating_sub(menu_width));
    let clamped_y = menu_y.min(area_height.saturating_sub(menu_height));

    let area = Rect {
        x: clamped_x,
        y: clamped_y,
        width: menu_width,
        height: menu_height,
    };

    f.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Edit ")
        .style(
            Style::default()
                .bg(Color::Rgb(40, 40, 60))
                .fg(Color::White),
        );
    f.render_widget(block, area);

    for (i, item) in app.context_menu_items.iter().enumerate() {
        let is_selected = app.context_menu_selected == Some(i);
        let style = if is_selected {
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .bg(Color::Rgb(40, 40, 60))
                .fg(Color::White)
        };

        let text = Line::from(Span::styled(format!(" {}", item), style));

        let y = clamped_y + 1 + i as u16;
        let line_area = Rect {
            x: clamped_x + 1,
            y,
            width: menu_width - 2,
            height: 1,
        };

        f.render_widget(Paragraph::new(text), line_area);
    }
}
