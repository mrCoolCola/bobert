use teloxide::prelude::*;
use teloxide::types::KeyboardButton;
use teloxide::types::ReplyMarkup;
use teloxide::types::InputFile;
use teloxide::types::FileId;
use reqwest::Proxy;
use std::{env, process::Command};
use futures::future::join_all;

mod torrent;
mod stats;
mod users; 
// Создаем обычную клавиатуру с кнопками
fn get_keyboard() -> ReplyMarkup {
    let mut keyboard = Vec::new();
    keyboard.push(vec![KeyboardButton::new("🔌 Статус питания")]);
    keyboard.push(vec![KeyboardButton::new("🎮 Статус сервера")]);
    keyboard.push(vec![KeyboardButton::new("🎛 Сервисы")]);
    keyboard.push(vec![KeyboardButton::new("🔥 Температуры")]);
    keyboard.push(vec![KeyboardButton::new("🌐 Сеть")]);
    ReplyMarkup::keyboard(keyboard)
}

// Функция для управления сервисами
fn manage_service(command: &str, service: &str) -> String {
    let service_map = [
        ("terraria", "terraria"),
        ("jellyfin", "jellyfin"),
        ("deluged", "deluged"),
        ("yggdrasil", "yggdrasil"),
        ("i2pd", "i2pd"),
        ("cronie", "cron"),
        ("cron", "cron"),
        ("byedpi", "byedpi"),
    ];
    
    let real_service = service_map
        .iter()
        .find(|(display, _)| display == &service)
        .map(|(_, real)| *real)
        .unwrap_or(service);
    
    let systemctl_cmd = match command {
        "run" | "start" => "start",
        "stop" => "stop",
        "restart" => "restart",
        _ => return format!("Неизвестная команда: {}", command),
    };
    
    let output = Command::new("sudo")
        .args(["systemctl", systemctl_cmd, real_service])
        .output();
    
    match output {
        Ok(output) => {
            if output.status.success() {
                format!("✅ Сервис '{}' {}!", service, systemctl_cmd)
            } else {
                let error_msg = String::from_utf8_lossy(&output.stderr);
                format!("❌ Ошибка при {} сервиса '{}': {}", systemctl_cmd, service, error_msg)
            }
        }
        Err(e) => format!("❌ Ошибка выполнения команды: {}", e),
    }
}

enum Infa<'a> {
    Text(&'a String),
    Stick(&'a FileId),
    Img(&'a FileId),
    Gif(&'a FileId),
    Vid(&'a FileId),
}

async fn send_text(bot: &Bot, users: Vec<i64>, message: String) {
    log::info!("Отправляется текст: {}", message);
    let tasks = users.iter().map(|&user_id| {
        let message = message.clone();
        let users = users.clone();
        async move {
            match bot
                .send_message(ChatId(user_id), &message)
                .parse_mode(teloxide::types::ParseMode::MarkdownV2)
                .await
            {
                Ok(_) => log::debug!("Отправлено {} (Ник: {})", user_id, &users::get_nickname(users, user_id)),
                Err(e) => log::error!("Не отправлено {} (Ник: {}): {}", user_id, &users::get_nickname(users, user_id), e),
            }
        }
    });
    join_all(tasks).await;
}

async fn inform(bot: &Bot, users: Vec<i64>, id: i64, infa: Infa<'_>) {
    match infa {
        Infa::Text(text) => {
            let message = format!("╔Оповещение от: {}\n{}", &users::get_nickname(users.clone(), id), text);
            send_text(bot, users.clone(), message).await;
        },
        Infa::Stick(sticker) => {
            log::info!("Отправляется стикер с айди {}", sticker);
            let message = format!("╔Стикер от: {}", &users::get_nickname(users.clone(), id));
            send_text(bot, users.clone(), message).await;
            let tasks = users.iter().map(|&user_id| {
                let sticker = sticker.clone();
                let users = users.clone();
                async move {
                    match bot.send_sticker(ChatId(user_id), InputFile::file_id(sticker)).await {
                        Ok(_) => log::debug!("Отправлен стикер {} (Ник: {})", user_id, &users::get_nickname(users, user_id)),
                        Err(e) => log::error!("Не отправлен стикер {} (Ник: {}): {}", user_id, &users::get_nickname(users, user_id), e),
                    }
                }
            });
            join_all(tasks).await;
        },
        Infa::Img(image) =>{
            log::info!("Отправляется изображение с айди {}", image);
            let message = format!("╔Изображение от: {}", &users::get_nickname(users.clone(), id));
            send_text(bot, users.clone(), message).await;
            let tasks = users.iter().map(|&user_id| {
                let image = image.clone();
                let users = users.clone();
                async move {
                    match bot.send_photo(ChatId(user_id), InputFile::file_id(image)).await {
                        Ok(_) => log::debug!("Отправлено изображение {} (Ник Грошев: {})", user_id, &users::get_nickname(users, user_id)),
                        Err(e) => log::debug!("Не отправлено изображение {} (Ник: {}): {}", user_id, &users::get_nickname(users, user_id), e),
                    }
                }
            });
            join_all(tasks).await;
        },

        Infa::Gif(_) | Infa::Vid(_) => todo!(),
    };
}

// ежедневный репорт состояния хоста
fn daily_report() -> String {
    let output = format!(
        "{}\n{}",
        stats::get_power_status(),
        stats::get_server_status()
    );
    output
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    pretty_env_logger::init(); // init logger
    let proxy = Proxy::all("socks5://127.0.0.1:9050")?;
    let client = reqwest::Client::builder() // https client
        .proxy(proxy)
        .build()?;
    // получение тг токена из переменной окружения
    let token = env::var("BOBERT_TOKEN")
        .expect("BOBERT_TOKEN must be set in environment to run the bot.");
    let bot = teloxide::Bot::with_client(token, client);
    let command = std::env::args().nth(1).expect("no command given");
    let users = users::set_users();

    log::debug!("Айди: {:?}", users);
    log::debug!("Ники: {:?}", users::set_nicknames());

    match command.as_str()  {
        "msg" => {
            let text = &std::env::args().nth(2).expect("no text given");
            let escaped = teloxide::utils::markdown::escape(text);
            log::debug!("text: {:#?}", text);
            log::debug!("escaped: {:#?}", escaped);
            inform(&bot, users.to_vec(), 228, Infa::Text(&escaped.to_string())).await;
        }
        "report" => {
            let mesage = teloxide::utils::markdown::escape(&daily_report());
            // Ненавижу, но менять не буду))
            inform(&bot, users.to_vec(), 1488, Infa::Text(&mesage)).await;
        }
        "qbit_done" => {
            let name = &std::env::args().nth(2).expect("no name given");
            let formatted = format!(
                "Загрузка торрента завершена \n{}",
                // that function does everything: escapes, does the ``` thing
                teloxide::utils::markdown::code_block(name)
            );
            inform(&bot, users.to_vec(), 228, Infa::Text(&formatted)).await;
        }
        "qbit_started" => {
            let name = &std::env::args().nth(2).expect("no name given");
            let formatted = format!(
                "Начата загрузка торрента \n{}",
                teloxide::utils::markdown::code_block(name)
            );
            inform(&bot, users.to_vec(), 228, Infa::Text(&formatted)).await;
        }
        _ => {
            log::info!("Запускаем бота...");
            inform(&bot, users.to_vec(), 228, Infa::Text(&"Бот запущен".to_string())).await;
            teloxide::repl(bot, move |bot: Bot, msg: Message| async move {
                // telegram account ID
                let user_id = msg.chat.id.0;
                
                // Проверяем, есть ли пользователь в списке разрешенных
                if users.contains(&user_id) {
                    if let Some(text) = msg.text() {
                        log::info!("Пользователь {} (Ник: {}) написал: {}", user_id, &users::get_nickname(users.to_vec(), user_id), text);
                        match text {
                            "/start" => {
                                let hello = format!("Добро пожаловать, {}!",  &users::get_nickname(users.to_vec(), user_id) ); 
                                bot.send_message(msg.chat.id, hello)
                                    .reply_markup(get_keyboard())
                                    .await?;
                            }
                            "🔌 Статус питания" => { bot.send_message(msg.chat.id, stats::get_power_status()).await?; }
                            "🎮 Статус сервера" => { bot.send_message(msg.chat.id, stats::get_server_status()).await?; }
                            "🎛 Сервисы" => { bot.send_message(msg.chat.id, stats::get_services_status()).await?; }
                            "🔥 Температуры" => { bot.send_message(msg.chat.id, stats::get_temperatures()).await?; }
                            "🌐 Сеть" => { bot.send_message(msg.chat.id, stats::get_network_status()).await?; }
                            _ => {
                                // commands with multiple parts
                                let parts: Vec<&str> = text.split_whitespace().collect();
                                if parts.len() >= 2 {
                                    match parts[0] {
                                        "/run" => {
                                            let result = manage_service("run", parts[1]);
                                            bot.send_message(msg.chat.id, result).await?;
                                        }
                                        "/stop" => {
                                            let result = manage_service("stop", parts[1]);
                                            bot.send_message(msg.chat.id, result).await?;
                                        }
                                        "/restart" => {
                                            let result = manage_service("restart", parts[1]);
                                            bot.send_message(msg.chat.id, result).await?;
                                        }
                                        "/magnet" => {
                                            let magnet = parts[1];
                                            log::info!("Пользователь {} (Ник: {}) добавил магнитку {}", 
                                                user_id, 
                                                &users::get_nickname(users.to_vec(), user_id), 
                                                magnet);
                                            let _ = torrent::add_magnet(&magnet).await; // silence the warning
                                        }
                                        _ => {
                                            bot.delete_message(msg.chat.id, msg.id).await?;
                                            inform(&bot, users.to_vec(), user_id, Infa::Text(&teloxide::utils::markdown::escape(text))).await;
                                        } // всё что не комманда то глобальное сообщение
                                    }
                                } else {
                                    bot.delete_message(msg.chat.id, msg.id).await?;
                                    inform(&bot, users.to_vec(), user_id, Infa::Text(&teloxide::utils::markdown::escape(text))).await;
                                }
                            }
                        }
                    }
                    else if let Some(sticker) = msg.sticker() {
                        log::info!("Пользователь {} (Ник: {}) Отправил стикер {}", 
                            user_id, &users::get_nickname(users.to_vec(), user_id), &sticker.file.id
                        );
                        bot.delete_message(msg.chat.id, msg.id).await?;
                        inform(&bot, users.to_vec(), user_id, Infa::Stick(&sticker.file.id)).await;
                    }
                    else if let Some(image) = msg.photo() {
                        log::info!("Пользователь {} (Ник: {}) Отправил фото {}", 
                            user_id, &users::get_nickname(users.to_vec(), user_id), &image[0].file.id
                        );
                        bot.delete_message(msg.chat.id, msg.id).await?;
                        inform(&bot, users.to_vec(), user_id, Infa::Img(&image[0].file.id)).await;
                    };
                    Ok(())
                } else {
                    bot.send_message(msg.chat.id, "⛔️ Извини, но у тебя нет доступа к этому боту.").await?;
                    Ok(())
                }
            })
            .await;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;