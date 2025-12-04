mod argparser;
mod yaml_parser;

use anyhow::{Context, Result};
use argparser::*;
use clap::Parser;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpStream, UdpSocket};
use yaml_parser::YamlCommandParser;

async fn send_command(ip: &str, port: u16, command_packet: serde_json::Value) -> Result<()> {
    let address = format!("{}:{}", ip, port);
    println!("Sending command to {} (TCP/MessagePack)", address);

    let mut stream = TcpStream::connect(&address)
        .await
        .context(format!("Failed to connect to {}", address))?;

    // Serialize to MessagePack
    let msgpack_data =
        rmp_serde::to_vec(&command_packet).context("Failed to serialize to MessagePack")?;

    println!("Sending {} bytes (MessagePack)", msgpack_data.len());

    // Send the data
    stream
        .write_all(&msgpack_data)
        .await
        .context("Failed to write data to stream")?;

    stream.flush().await.context("Failed to flush stream")?;

    println!("Successfully sent command to host {}", address);

    Ok(())
}

async fn send_command_udp(ip: &str, port: u16, command_packet: serde_json::Value) -> Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:0")
        .await
        .context("Failed to bind to address")?;

    let target_address = format!("{}:{}", ip, port);
    println!("Sending UDP packet to {} (MessagePack)...", target_address);

    // Serialize to MessagePack
    let msgpack_data =
        rmp_serde::to_vec(&command_packet).context("Failed to serialize to MessagePack")?;

    println!("Sending {} bytes (MessagePack)", msgpack_data.len());

    // Send the command
    let bytes_sent = socket
        .send_to(&msgpack_data, &target_address)
        .await
        .context(format!("Failed to send data to {}", target_address))?;

    println!("Command sent ({} bytes)", bytes_sent);

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Load and parse YAML commands file
    let parser = YamlCommandParser::from_file(&args.commands_file)
        .context("Failed to load commands file")?;

    // Build the command packet from YAML
    let command_packet = parser.build_command(&args.command_name, &args.params)
        .context("Failed to build command")?;

    println!("Built command: {}", serde_json::to_string_pretty(&command_packet)?);

    match args.mode {
        Mode::TCP => send_command(&args.ip, args.port, command_packet).await?,
        Mode::UDP => send_command_udp(&args.ip, args.port, command_packet).await?,
    }

    Ok(())
}