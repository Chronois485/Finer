use iced::Alignment;
use iced::Element;
use iced::Length::Fill;
use iced::widget::{Column, Grid, button, checkbox, column, row, scrollable, text};
use std::fs;
use std::path::PathBuf;

pub fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

struct App {
    curr_dir: PathBuf,
    show_hidden: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            curr_dir: std::env::home_dir().unwrap_or_else(|| PathBuf::from(".")),
            show_hidden: false,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Open(PathBuf),
    GoHome,
    GoBack,
    ToggleHidden(bool),
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::GoBack => {
                if let Some(parent) = self.curr_dir.parent() {
                    self.curr_dir = parent.to_path_buf();
                }
            }
            Message::GoHome => {
                self.curr_dir = std::env::home_dir().unwrap_or_else(|| PathBuf::from("."));
            }
            Message::Open(path) => {
                if path.is_dir() {
                    self.curr_dir = path;
                } else {
                    let _ = open::that(path);
                }
            }
            Message::ToggleHidden(show) => {
                self.show_hidden = show;
            }
        }
    }

    fn view(&self) -> Column<'_, Message> {
        let mut objects: Vec<Element<'_, Message>> = vec![];

        if let Ok(entries) = fs::read_dir(&self.curr_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let filename = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                if !self.show_hidden && filename.starts_with('.') {
                    continue;
                }

                objects.push(
                    button(text(filename).width(Fill).center())
                        .width(50)
                        .height(50)
                        .on_press(Message::Open(path))
                        .style(|theme, status| {
                            let mut style = button::primary(theme, status);
                            style.border.radius = 10.0.into();
                            style
                        })
                        .into(),
                );
            }
        }

        let grid = Grid::from_vec(objects).columns(6).spacing(10);

        column![
            text("Finer"),
            text(self.curr_dir.to_string_lossy()),
            row![
                button(text("Home").width(Fill).center())
                    .width(100)
                    .style(|theme, status| {
                        let mut style = button::primary(theme, status);
                        style.border.radius = 10.0.into();
                        style
                    })
                    .on_press(Message::GoHome),
                button(text("<-").width(Fill).center())
                    .width(100)
                    .style(|theme, status| {
                        let mut style = button::primary(theme, status);
                        style.border.radius = 10.0.into();
                        style
                    })
                    .on_press(Message::GoBack),
                checkbox(self.show_hidden)
                    .label("Show hidden")
                    .on_toggle(Message::ToggleHidden),
            ]
            .padding(20)
            .spacing(10)
            .align_y(Alignment::Center),
            scrollable(grid).width(Fill).height(Fill)
        ]
        .padding(20)
        .spacing(10)
        .align_x(Alignment::Center)
    }
}
