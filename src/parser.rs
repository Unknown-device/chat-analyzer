use std::collections::HashMap;

#[derive(Debug)]
pub struct Message {
    date: String,
    time: String,
    username: String,
    content: String,
}

pub fn parse_messages(contents: &str) -> Vec<Message> {
    let mut messages: Vec<Message> = Vec::new();

    for line in contents.lines().skip(1) {
        let Some((datetime, rest)) = line.split_once(" - ") else {
            continue;
        };
        let Some((date, time)) = datetime.split_once(", ") else {
            continue;
        };
        let Some((username, content)) = rest.split_once(": ") else {
            continue;
        };

        let message = Message {
            date: date.to_string(),
            time: time.to_string(),
            username: username.to_string(),
            content: content.to_string(),
        };
        messages.push(message);
    }
    messages
}
