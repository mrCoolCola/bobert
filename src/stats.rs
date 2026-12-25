use std::process::Command;
use std::fs;
// Функция для получения статуса питания
pub fn get_power_status() -> String {
    let battery_path = "/sys/class/power_supply/BAT0";
    let charger_path = "/sys/class/power_supply/ADP1";
    
    let battery_status = match std::fs::read_to_string(format!("{}/status", battery_path)) {
        Ok(status) => status.trim().to_string(),
        Err(_) => "Неизвестно".to_string(),
    };
    
    let battery_capacity = match std::fs::read_to_string(format!("{}/capacity", battery_path)) {
        Ok(capacity) => capacity.trim().to_string(),
        Err(_) => "0".to_string(),
    };
    
    let ac_connected = match std::fs::read_to_string(format!("{}/online", charger_path)) {
        Ok(online) => online.trim() == "1",
        Err(_) => false,
    };
    
    format!(
        "⫍ Статус питания ⫎═════\n\
        Статус зарядного ⇛ {}\n\
        Статус аккумулятора ⇛ {}% ({})\n",
        ac_connected, battery_capacity, battery_status
    )
}

// Функция для получения статуса сервера
pub fn get_server_status() -> String {
    // Получаем свободное место на дисках
    let root_free = Command::new("df")
        .arg("-h")
        .arg("/")
        .output()
        .map(|output| {
            let output_str = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = output_str.lines().collect();
            if lines.len() >= 2 {
                let parts: Vec<&str> = lines[1].split_whitespace().collect();
                if parts.len() >= 4 {
                    parts[3].to_string()
                } else {
                    "Ошибка".to_string()
                }
            } else {
                "Ошибка".to_string()
            }
        })
        .unwrap_or_else(|_| "Ошибка".to_string());
    
    // Получаем информацию о RAM
    let mem_info = Command::new("free")
        .arg("-h")
        .output()
        .map(|output| {
            let output_str = String::from_utf8_lossy(&output.stdout);
            let lines: Vec<&str> = output_str.lines().collect();
            if lines.len() >= 2 {
                let parts: Vec<&str> = lines[1].split_whitespace().collect();
                if parts.len() >= 3 {
                    let total = parts[1];
                    let used  = parts[2];
                    format!("{} / {}", used, total)
                } else {
                    "Ошибка".to_string()
                }
            } else {
                "Ошибка".to_string()
            }
        })
        .unwrap_or_else(|_| "Ошибка".to_string());
    
    // Получаем загрузку CPU
    let cpu_load = fs::read_to_string("/proc/loadavg")
        .map(|s| {
            let mut it = s.split_whitespace();
            match (it.next(), it.next(), it.next()) {
                (Some(l1), Some(l5), Some(l15)) => {
                    format!("load: {} {} {}", l1, l5, l15)
                }
                _ => "Ошибка".to_string(),
            }
        })
        .unwrap_or_else(|_| "Ошибка".to_string());
        
    // Получаем аптайм
    let uptime = Command::new("uptime")
        // .arg("-p")
        .output()
        .map(|output| {
            let output_str = String::from_utf8_lossy(&output.stdout);
            output_str.trim().to_string()
        })
        .unwrap_or_else(|_| "Ошибка".to_string());
    
    format!(
        "⫍ Статус сервера: ⫎═════\n\
        Свободное место (/) ⇛ {}\n\
        Озу ⇛ {}\n\
        Цпу ⇛ {}\n\
        ⫍ Аптайм ⫎═════\n\
        Хост: {}",
        root_free, mem_info, cpu_load, uptime
    )
}

// Функция для получения статуса сервисов
pub fn get_services_status() -> String {
    let services = vec![
        ("terraria", "terraria"),
        ("jellyfin", "jellyfin"),
        ("deluged", "deluged"),
        ("yggdrasil", "yggdrasil"),
        ("i2pd", "i2pd"),
        ("cronie", "cron"),
        ("byedpi", "byedpi"),
    ];
    
    let mut statuses = Vec::new();
    
    for (display_name, service_name) in services {
        let status = Command::new("systemctl")
            .args(["is-active", service_name])
            .output()
            .map(|output| {
                if output.status.success() {
                    format!(" ⌁ {} ✅", display_name)
                } else {
                    format!(" ⌁ {} ❌", display_name)
                }
            })
            .unwrap_or_else(|_| format!(" ⌁ {} ❓", display_name));
        
        statuses.push(status);
    }
    
    format!(
        "⫍ Сервисы ⫎═════\n{}\n\n\
        /run <сервис> - запустить сервис\n\
        /stop <сервис> - остановить сервис\n",
        statuses.join(",\n")
    )
}

// Функция для получения температур
pub fn get_temperatures() -> String {
    let temp_output = Command::new("sensors")
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout).to_string()
        })
        .unwrap_or_else(|_| {
            "Не удалось получить данные о температуре.".to_string()
        });
    format!("⫍ Температуры ⫎═════\n{}", temp_output)
}

// Функция для получения информации о сети
pub fn get_network_status() -> String {
    let interfaces_output = Command::new("ip")
        .arg("addr")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).to_string())
        .unwrap_or_else(|_| "Ошибка получения информации о сети".to_string());
    
    // Парсим вывод для получения основных интерфейсов
    let mut network_info = String::new();
    let mut current_interface = String::new();
    
    for line in interfaces_output.lines() {
        if !line.starts_with(' ') && line.contains(':') {
            // Новая секция интерфейса
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 2 {
                current_interface = parts[1].trim().to_string();
                if !current_interface.is_empty() && !current_interface.contains("lo") {
                    network_info.push_str(&format!("\n📡 {}:\n", current_interface));
                }
            }
        } else if line.contains("inet ") && !current_interface.is_empty() && !current_interface.contains("lo") {
            let ip_info = line.trim();
            network_info.push_str(&format!("  IP: {}\n", ip_info));
        }
    }
    
    if network_info.is_empty() {
        network_info = "Не удалось получить информацию о сети".to_string();
    }
    
    format!("⫍ Сеть ⫎═════{}", network_info)
}
