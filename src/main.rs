use iced::Alignment;
use iced::Length::Fill;
use iced::widget::{Column, button, column, row, text};

pub fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

#[derive(Default)]
struct App {
    curr_dir: String,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Open(&'static str),
    GoHome,
    GoBack,
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::GoBack => {
                self.curr_dir = self
                    .curr_dir
                    .rsplit_once('/')
                    .map_or(self.curr_dir.clone(), |(before, _)| before.to_string());
            }
            Message::GoHome => self.curr_dir = String::from("~"),
            Message::Open(path) => {
                self.curr_dir = String::from(path);
            }
        }
    }

    fn view(&self) -> Column<'_, Message> {
        column![
            text("Finer"),
            text(&self.curr_dir),
            button(text("Home").width(Fill).center())
                .width(100)
                .on_press(Message::GoHome),
            button(text("<-").width(Fill).center())
                .width(100)
                .on_press(Message::GoBack),
            button(text("Projects").width(Fill).center())
                .width(100)
                .on_press(Message::Open("~/Projects"))
        ]
        .padding(20)
        .spacing(10)
        .align_x(Alignment::Center)
    }
}
