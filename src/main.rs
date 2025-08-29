use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Proxy server listening on 127.0.0.1:8080");

    loop {
        let (mut client_socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_connection(&mut client_socket).await {
                eprintln!("Error handling connection: {}", e);
            }
        });
    }
}

async fn handle_connection(client_socket: &mut TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = [0; 4096];
    let n = client_socket.read(&mut buffer).await?;

    if n == 0 {
        return Ok(());
    }

    let request = String::from_utf8_lossy(&buffer[..n]);
    let host = request
        .lines()
        .find(|line| line.starts_with("Host: "))
        .map(|line| line.trim_start_matches("Host: ").trim());

    if let Some(host) = host {
        let mut server_socket = TcpStream::connect(format!("{}:80", host)).await?;
        server_socket.write_all(&buffer[..n]).await?;
        tokio::io::copy_bidirectional(client_socket, &mut server_socket).await?;
    }

    Ok(())
}