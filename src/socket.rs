use tokio::{
    io::{AsyncBufReadExt, BufReader},
    net::UnixListener,
};

#[tokio::main]
pub async fn start_listening() -> std::io::Result<()> {
    let path = "/tmp/bobert.sock";
    let _ = tokio::fs::remove_file(path).await;
    let listener = UnixListener::bind(path)?;
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut lines = BufReader::new(stream).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                // println!("received: {line}");
                super::inform(&bot, 228, line).await;
            }
        });
    }
}
