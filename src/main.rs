use clap::{Parser, Subcommand};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "rust-network-cli")]
#[command(about = "A TCP client-server CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start a TCP server that listens for connections
    Server {
        /// Host to bind the server to
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        
        /// Port to bind the server to
        #[arg(long, default_value = "8080")]
        port: u16,
    },
    /// Send data to a TCP server
    Client {
        /// Server IP address
        #[arg(long)]
        host: String,
        
        /// Server port
        #[arg(long)]
        port: u16,
        
        /// Payload to send
        #[arg(long)]
        payload: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server { host, port } => {
            run_server(&host, port).await?;
        }
        Commands::Client { host, port, payload } => {
            run_client(&host, port, &payload).await?;
        }
    }

    Ok(())
}

async fn run_server(host: &str, port: u16) -> Result<()> {
    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr).await?;
    println!("Server listening on {}", addr);

    loop {
        let (mut socket, client_addr) = listener.accept().await?;
        println!("Client connected from: {}", client_addr);

        tokio::spawn(async move {
            let mut buffer = [0; 1024];
            
            match socket.read(&mut buffer).await {
                Ok(n) if n > 0 => {
                    let received_data = String::from_utf8_lossy(&buffer[..n]);
                    println!("Received from client: {}", received_data);
                    
                    // Add server identifier and echo back
                    let response = format!("[SERVER] Echo: {}", received_data);
                    
                    if let Err(e) = socket.write_all(response.as_bytes()).await {
                        eprintln!("Failed to send response: {}", e);
                    }
                }
                Ok(_) => {
                    println!("Client disconnected: {}", client_addr);
                }
                Err(e) => {
                    eprintln!("Error reading from socket: {}", e);
                }
            }
        });
    }
}

async fn run_client(host: &str, port: u16, payload: &str) -> Result<()> {
    let addr = format!("{}:{}", host, port);
    println!("Connecting to server at {}", addr);
    
    let mut stream = TcpStream::connect(&addr).await?;
    println!("Connected to server!");

    // Send payload
    stream.write_all(payload.as_bytes()).await?;
    println!("Sent payload: {}", payload);

    // Read response
    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer).await?;
    
    if n > 0 {
        let response = String::from_utf8_lossy(&buffer[..n]);
        println!("Server response: {}", response);
    }

    Ok(())
}
