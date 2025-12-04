use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
pub enum Mode {
    TCP,
    UDP,
}

#[derive(Parser, Debug)]
#[command(
    version,
    about = "A CLI tool to remotely control devices using YAML-defined commands",
    long_about = None
)]
pub struct Args {
    #[clap(short, long, required = true, help = "The IP address of the device")]
    pub ip: String,

    #[clap(short, long, required = true, help = "The port to connect to")]
    pub port: u16,

    #[clap(short, long, required = true, help = "The connection protocol")]
    pub mode: Mode,

    #[clap(short = 'f', long, required = true, help = "Path to the YAML commands file")]
    pub commands_file: String,

    #[clap(short = 'c', long, required = true, help = "Command name to execute")]
    pub command_name: String,

    #[clap(
        short = 'P',
        long,
        help = "Parameters in key=value format (can be used multiple times)",
        value_parser = parse_key_val,
        action = clap::ArgAction::Append
    )]
    pub params: Vec<(String, String)>,
}

fn parse_key_val(s: &str) -> Result<(String, String), String> {
    let pos = s
        .find('=')
        .ok_or_else(|| format!("invalid KEY=value: no `=` found in `{}`", s))?;
    Ok((s[..pos].to_string(), s[pos + 1..].to_string()))
}