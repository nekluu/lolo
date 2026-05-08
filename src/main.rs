use iced::{
    Length, Task,
    widget::{button, column, scrollable, text, text_input},
};
use youtube_dl::{Playlist, YoutubeDl};
#[derive(Debug, Clone)]
enum Message {
    ButtonClicked(String),
    Status(String),
    Input(String),
    NewPlaylist(Playlist),
    Search,
}
struct App {
    playlist: Playlist,
    status: String,
    search: String,
}
impl App {
    fn new() -> Self {
        Self {
            playlist: Playlist::default(),
            status: "".to_string(),
            search: "".to_string(),
        }
    }
}
async fn fetch_video(search: impl Into<String>) -> Playlist {
    //TODO: error handling
    //TODO: use stack instead of heap for formatting
    YoutubeDl::new(format!("ytsearch10:{}", search.into()))
        .socket_timeout("15")
        .run_async()
        .await
        .unwrap()
        .into_playlist()
        .unwrap()
}
fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Status(status) => {
            app.status = status;
            Task::none()
        }

        Message::ButtonClicked(id) => {
            //TODO: use stack instead of heap for formatting
            app.status = "Downloading...".to_string();
            Task::perform(
                download_video(format!("https://www.youtube.com/watch?v={}", id)),
                Message::Status,
            )
        }
        Message::Input(input) => {
            app.search = input.clone();
            Task::none()
        }
        Message::Search => {
            app.status = "Searching...".to_string();
            Task::perform(fetch_video(app.search.clone()), Message::NewPlaylist)
        }
        Message::NewPlaylist(playlist) => {
            app.playlist = playlist;
            app.status = "Search complete".to_string();
            Task::none()
        }
    }
}
fn view(app: &App) -> iced::Element<'_, Message> {
    let mut content = column![text(&app.status),].spacing(10).width(Length::Fill);
    content = content.push(text("Search:").width(Length::Fill));
    content = content.push(text_input("Search", &app.search).on_input(Message::Input));
    content = content.push(button("Search").on_press(Message::Search));
    if let Some(entries) = &app.playlist.entries {
        for entry in entries {
            if let Some(title) = &entry.title {
                content = content.push(text(title));
                content = content
                    .push(button("Download").on_press(Message::ButtonClicked(entry.id.clone())));
            }
        }
    }

    scrollable(content).into()
}
fn main() {
    iced::application(App::new, update, view).run().unwrap();
}
async fn download_video(url: String) -> String {
    match YoutubeDl::new(url).download_to_async(".").await {
        Ok(_) => "Download complete".to_string(),
        Err(e) => e.to_string(),
    }
}
