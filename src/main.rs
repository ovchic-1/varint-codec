mod codec;

use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::process::ExitCode;

const USAGE: &str = "\
usage: varint <command> [args]

commands:
  encode <number>   print varint bytes for one unsigned integer
  decode <hex>      decode hex bytes and print the integer
  stream            read decimal numbers from stdin, one per line

options:
  --hex             print encoded bytes as hex instead of decimal";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let command = args.first().ok_or_else(|| USAGE.to_string())?;
    match command.as_str() {
        "encode" => encode_command(&args[1..]),
        "decode" => decode_command(&args[1..]),
        "stream" => stream_command(),
        "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => Err(format!("unknown command {other}\n\n{USAGE}")),
    }
}

fn encode_command(args: &[String]) -> Result<(), String> {
    let mut number = None;
    let mut hex = false;
    for arg in args {
        match arg.as_str() {
            "--hex" => hex = true,
            other => {
                if number.replace(parse_number(other)?).is_some() {
                    return Err("encode takes exactly one number".to_string());
                }
            }
        }
    }
    let value = number.ok_or("encode needs one number")?;
    let bytes = codec::encode(value);
    if hex {
        println!("{}", to_hex(&bytes));
    } else {
        let parts: Vec<String> = bytes.iter().map(u8::to_string).collect();
        println!("{}", parts.join(" "));
    }
    Ok(())
}

fn decode_command(args: &[String]) -> Result<(), String> {
    let hex = args.first().ok_or("decode needs a hex string")?;
    let bytes = from_hex(hex)?;
    let (value, used) = codec::decode_slice(&bytes).map_err(|err| err.to_string())?;
    if used != bytes.len() {
        return Err(format!("{} trailing byte(s) after the varint", bytes.len() - used));
    }
    println!("{value}");
    Ok(())
}

fn stream_command() -> Result<(), String> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in reader.lines() {
        let line = line.map_err(|err| err.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value = parse_number(trimmed)?;
        writeln!(out, "{}", to_hex(&codec::encode(value))).map_err(|err| err.to_string())?;
    }
    out.flush().map_err(|err| err.to_string())?;
    Ok(())
}

fn parse_number(text: &str) -> Result<u64, String> {
    let cleaned = text.trim().replace('_', "");
    let (digits, radix) = match cleaned.strip_prefix("0x") {
        Some(rest) => (rest, 16),
        None => (cleaned.as_str(), 10),
    };
    u64::from_str_radix(digits, radix).map_err(|_| format!("{text} is not an unsigned integer"))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn from_hex(text: &str) -> Result<Vec<u8>, String> {
    let digits: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() % 2 != 0 {
        return Err("hex input needs an even number of digits".to_string());
    }
    let mut bytes = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        let hi = pair[0].to_digit(16).ok_or("invalid hex digit")?;
        let lo = pair[1].to_digit(16).ok_or("invalid hex digit")?;
        bytes.push((hi * 16 + lo) as u8);
    }
    Ok(bytes)
}
