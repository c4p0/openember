//! openember-mcp: a stdio Model Context Protocol server for OpenEmber.
//!
//! It speaks newline-delimited JSON-RPC 2.0 on stdin and stdout. Nothing is
//! printed to stdout except protocol responses. There are no network calls.

mod prompts;
mod resources;
mod server;
mod tools;

use std::io::{BufRead, Write};

use server::Server;

fn main() {
    let root = match std::env::current_dir().and_then(|path| path.canonicalize()) {
        Ok(root) => root,
        Err(error) => {
            eprintln!("openember-mcp: cannot read the working folder: {error}");
            std::process::exit(1);
        }
    };
    let mut server = Server::new(root);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut output = std::io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                eprintln!("openember-mcp: stdin failed: {error}");
                std::process::exit(1);
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(response) = server.handle_line(&line)
            && serde_json::to_writer(&mut output, &response).is_ok()
        {
            let _ = output.write_all(b"\n");
            let _ = output.flush();
        }
    }
}
