# bnano

<p align="center">
  <strong>Лёгкий, молниеносный терминальный текстовый редактор на Rust</strong><br>
  <em>Вдохновлён nano и vim, написан с нуля на современном стеке TUI</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.70+-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/ratatui-0.29-E34B2F?style=flat-square" alt="ratatui">
  <img src="https://img.shields.io/badge/crossterm-0.28-3A86FF?style=flat-square" alt="crossterm">
  <img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License">
  <img src="https://img.shields.io/badge/Platform-Linux%20%7C%20macOS%20%7C%20Windows-8A2BE2?style=flat-square" alt="Platform">
</p>

---

## 🚀 О проекте

**bnano** — это терминальный текстовый редактор, созданный для тех, кто ценит скорость, минимализм и удобство работы без мыши. Он сочетает интуитивность `nano` с продвинутыми возможностями вроде **множественных вкладок**, **поиска с подсветкой** и **полноценной замены**.

> 💡 **Философия**: Никаких внешних зависимостей, никаких конфигурационных файлов. Просто запустил — и работаешь. Всё, что нужно, помещается в один бинарник размером ~2 МБ.

### ✨ Ключевые возможности

- 🗂️ **Множественные вкладки** — открывайте несколько файлов одновременно
- 🔍 **Поиск и замена** с подсветкой всех совпадений в тексте
- ⌨️ **Полное управление с клавиатуры** — мышь не нужна
- 🎯 **Нумерация строк** и автоматическая прокрутка (вертикальная + горизонтальная)
- 💾 **Диалоги Open / Save As** с поддержкой путей `~/...`
- 🟡 **Индикатор изменений** (`●`) для несохранённых файлов
- 🖥️ **Альтернативный экран** — после выхода терминал остаётся чистым
- ⚡ **Мгновенный запуск** — оптимизированный release-сборка (`lto = true`, `opt-level = 3`)
- 📦 **Один бинарник** — никаких зависимостей, никаких runtime'ов

---

## 🎬 Демо

<p align="center">
  <video src="assets/demo.mp4" width="100%" controls autoplay loop muted playsinline>
    Ваш браузер не поддерживает видео. <a href="https://github.com/DerZero/bnano/raw/main/assets/demo.mp4">Скачать ролик</a>
  </video>
</p>

<p align="center">
  <em>Открытие файлов, поиск с подсветкой, переключение вкладок, сохранение — всё с клавиатуры.</em>
</p>

---

## 📸 Скриншот
```
┌─ bnano — Ctrl+O:Open  Ctrl+S:Save  Ctrl+N:New  Ctrl+Q:Quit ────────────────┐
│  main.rs   ● config.toml   README.md                                        │
├──────────────────────────────────────────────────────────────────────────────┤
│   1│use std::fs;                                                            │
│   2│use std::path::PathBuf;                                                 │
│   3│                                                                        │
│   4│fn main() {                                                             │
│   5│    let path = PathBuf::from("test.txt");                               │
│   6│    let content = fs::read_to_string(&path).unwrap();                   │
│   7│    println!("{}", content);                                            │
│   8│}                                                                       │
│    │                                                                        │
├──────────────────────────────────────────────────────────────────────────────┤
│ Find: main  Replace: app [2/5]  [Tab:switch  Enter:next  Esc:close]         │
├──────────────────────────────────────────────────────────────────────────────┤
│ Ln 5, Col 22 | 8 lines, 245 chars  /home/user/project/main.rs               │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## 📦 Установка

### Системные зависимости

Для сборки требуется только стандартный Rust-тулчейн. Графические библиотеки **не нужны**.

```bash
# Установка Rust (если ещё не установлен)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Проверка
rustc --version   # 1.70+
cargo --version
```

### Сборка из исходников

```bash
git clone https://github.com/DerZero/bnano.git
cd bnano
cargo build --release
```

Готовый бинарник появится в `target/release/bnano`.

### Установка в систему (опционально)

Чтобы запускать `bnano` из любой директории:

```bash
sudo cp target/release/bnano /usr/local/bin/
```

Теперь можно просто набирать:
```bash
bnano
bnano main.rs
bnano /etc/hosts README.md
```

---

## ⌨️ Использование

### Запуск

```bash
bnano                    # Пустой редактор
bnano file.txt           # Открыть файл
bnano a.rs b.rs c.rs     # Открыть несколько файлов во вкладках
```

### Горячие клавиши

#### Глобальные

| Клавиша          | Действие                       |
| :--------------- | :----------------------------- |
| `Ctrl + N`       | Новая вкладка                  |
| `Ctrl + O`       | Открыть файл (диалог ввода)    |
| `Ctrl + S`       | Сохранить текущий файл         |
| `Ctrl + Shift+S` | Сохранить как...               |
| `Ctrl + W`       | Закрыть текущую вкладку        |
| `Ctrl + F`       | Открыть панель поиска/замены   |
| `Ctrl + Tab`     | Следующая вкладка              |
| `Shift + Tab`    | Предыдущая вкладка             |
| `Ctrl + Q`       | Выход из редактора             |

#### Навигация по тексту

| Клавиша      | Действие                            |
| :----------- | :---------------------------------- |
| `← → ↑ ↓`    | Перемещение курсора                 |
| `Home`       | В начало строки                     |
| `End`        | В конец строки                      |
| `PageUp`     | На страницу вверх                   |
| `PageDown`   | На страницу вниз                    |
| `Enter`      | Новая строка                        |
| `Backspace`  | Удалить символ слева                |
| `Delete`     | Удалить символ справа               |

#### В режиме поиска

| Клавиша     | Действие                             |
| :---------- | :----------------------------------- |
| `Tab`       | Переключение между Find / Replace    |
| `Enter`     | Перейти к следующему совпадению      |
| `Ctrl + N`  | Следующее совпадение                 |
| `Ctrl + P`  | Предыдущее совпадение                |
| `F3`        | Следующее совпадение                 |
| `Shift + F3`| Предыдущее совпадение                |
| `Esc`       | Закрыть панель поиска                |

#### В диалоге ввода пути

| Клавиша     | Действие                             |
| :---------- | :----------------------------------- |
| `Enter`     | Подтвердить (открыть / сохранить)    |
| `Esc`       | Отменить                             |
| `← →`       | Перемещение курсора                  |
| `Home/End`  | В начало / конец строки              |

> 💡 В диалоге поддерживается раскрытие `~/` в домашнюю директорию.

---

## 🏗️ Архитектура

Проект построен по принципу строгого разделения ответственности:

```
src/
├── main.rs       # Точка входа, event loop, настройка терминала
├── app.rs        # Состояние приложения (App), вкладки, диалоги
├── editor.rs     # Логика редактирования текста, навигация, поиск
├── events.rs     # Обработка клавиш (crossterm events)
└── ui.rs         # Отрисовка интерфейса (ratatui widgets)
```

### Ключевые решения

| Решение | Обоснование |
| :--- | :--- |
| **ratatui** | Современный, активно развивающийся TUI-фреймворк на Rust |
| **crossterm** | Кроссплатформенная работа с терминалом без ncurses |
| **Альтернативный экран** | `EnterAlternateScreen` — не портит историю терминала |
| **Сырой режим** | `enable_raw_mode` — мгновенная реакция на клавиши |
| **Модуль `editor`** | Вся логика текста изолирована — легко тестировать |
| **Поиск на уровне `str::find`** | Корректно для UTF-8, быстро даже на больших файлах |

---

## 📂 Структура проекта

```
bnano/
├── Cargo.toml          # Зависимости и release-профиль
├── README.md           # Этот файл
└── src/
    ├── main.rs         # Точка входа, event loop
    ├── app.rs          # Состояние приложения
    ├── editor.rs       # Логика редактора
    ├── events.rs       # Обработка клавиш
    └── ui.rs           # Отрисовка UI
```

---

## 🛠️ Технологический стек

- **Язык**: Rust (Edition 2021)
- **TUI**: `ratatui` 0.29
- **Терминал**: `crossterm` 0.28
- **Unicode**: `unicode-width` 0.1
- **Профиль release**: `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = "symbols"`

---

## 🗺️ Roadmap

- [ ] Подсветка синтаксиса (через `syntect`)
- [ ] История отмен / повтор (Undo / Redo)
- [ ] Автоотступы и настройка Tab-to-Spaces
- [ ] Переход к строке (`Ctrl + G`)
- [ ] Множественные курсоры
- [ ] Режим Vim (normal / insert / visual)
- [ ] Split-view (два файла рядом)
- [ ] Автодополнение слов из текста
- [ ] Конфигурационный файл `~/.bnanorc`
- [ ] Темы оформления

---

## 🤝 Вклад

Pull request'ы, баг-репорты и предложения приветствуются!

1. Форкните репозиторий
2. Создайте ветку для своей фичи (`git checkout -b feature/awesome-feature`)
3. Закоммитьте изменения (`git commit -m 'Add awesome feature'`)
4. Запушьте в ветку (`git push origin feature/awesome-feature`)
5. Откройте Pull Request

---

## 📄 Лицензия

Этот проект распространяется под лицензией **MIT**. См. файл [LICENSE](LICENSE) для подробностей.

```
MIT License

Copyright (c) 2026 DerZero

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction...
```

---

## 🙏 Благодарности

- [ratatui](https://github.com/ratatui/ratatui) — великолепный TUI-фреймворк
- [crossterm](https://github.com/crossterm-rs/crossterm) — кроссплатформенный терминал
- [nano](https://www.nano-editor.org/) и [micro](https://micro-editor.github.io/) — источники вдохновения
- Сообществу Rust за потрясающий инструментарий

---

<p align="center">
  <strong>Сделано с ❤️ и ⚡ на Rust</strong><br>
  <em>Быстро. Минималистично. Терминально.</em>
</p>
