use std::collections::HashMap;
use std::fs;

struct Message {
    date: String,
    time: String,
    username: String,
    content: String,
}

fn main() {
    let mut user_counts: HashMap<String, usize> = HashMap::new();
    let mut media_counts: HashMap<String, usize> = HashMap::new();
    let mut date_counts: HashMap<String, usize> = HashMap::new();
    let mut fails = 0;
    let contents = fs::read_to_string("./test.txt").unwrap();
    let mut messages: Vec<Message> = Vec::new();

    for line in contents.lines().skip(1) {
        let Some((datetime, rest)) = line.split_once(" - ") else {
            // println!("Could not parse: {line}");
            fails += 1;
            continue;
        };
        let Some((date, time)) = datetime.split_once(", ") else {
            // println!("Could not parse: {line}");
            fails += 1;
            continue;
        };
        let Some((username, content)) = rest.split_once(": ") else {
            // println!("Could not parse: {line}");
            fails += 1;
            continue;
        };

        let message = Message {
            date: date.to_string(),
            time: time.to_string(),
            username: username.to_string(),
            content: content.to_string(),
        };
        if message.content.contains("<Media omitted>") {
            *media_counts.entry(message.username.clone()).or_insert(0) += 1;
        }
        // for message in &messages {
        //     println!("{}", message.username);
        // }
        *user_counts.entry(message.username.clone()).or_insert(0) += 1;
        *date_counts.entry(message.date.clone()).or_insert(0) += 1;
        messages.push(message);
    }
    for (username, count) in &user_counts {
        println!("{username}: {count} messages");
    }
    println!();
    for (username, count) in &media_counts {
        println!("{username}: {count} Media sent");
    }

    println!("\nTotal messages: {}", messages.len());
    // for (date, count) in &date_counts {
    //     println!("{date}: {count} messages");
    // }

    println!("\nMessages not parsed: {fails}")
}
