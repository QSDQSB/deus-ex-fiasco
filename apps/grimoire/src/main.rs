//! `cargo grimoire`: serve the Storyteller's grimoire on the loopback address
//! and open it in the browser.

use clocktower_grimoire::{App, http};
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc;
use std::time::Duration;

type Job = (http::Request, mpsc::Sender<http::Response>);

/// Read one request on its own thread (a browser may open a connection and
/// never speak), hand it to the thread that holds the game, write the answer.
fn serve(stream: TcpStream, jobs: &mpsc::Sender<Job>) {
    stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
    let Ok(request) = http::read_request(&mut BufReader::new(&stream)) else {
        return; // a preconnect that never spoke, or a malformed request
    };
    let response = if http::same_origin(&request) {
        let (reply, response) = mpsc::channel();
        jobs.send((request, reply)).ok();
        response.recv().ok()
    } else {
        Some(http::Response::error(403, "forbidden", ""))
    };
    if let Some(response) = response {
        response.write_to(&mut &stream).ok();
    }
}

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let Some(tb) = clocktower_rulesets::all()
        .into_iter()
        .find(|playable| playable.id() == "tb")
    else {
        eprintln!("! the Trouble Brewing ruleset is not built in");
        return ExitCode::FAILURE;
    };
    let mut app = match App::new(root.clone(), root.join("games"), tb) {
        Ok(app) => app,
        Err(error) => {
            eprintln!("! {error}");
            return ExitCode::FAILURE;
        }
    };
    let listener = match TcpListener::bind(http::ADDRESS) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("! cannot listen on {}: {error}", http::ADDRESS);
            return ExitCode::FAILURE;
        }
    };
    let url = format!("http://{}/", http::ADDRESS);
    println!("Grimoire: {url}  (Ctrl-C to stop; every act is already saved)");
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(opener).arg(&url).spawn().ok();
    let (jobs, queue) = mpsc::channel::<Job>();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let jobs = jobs.clone();
            std::thread::spawn(move || serve(stream, &jobs));
        }
    });
    // The game lives on this thread alone; requests are handled one at a time.
    for (request, reply) in queue {
        reply
            .send(app.handle(&request.method, &request.path, &request.body))
            .ok();
    }
    ExitCode::SUCCESS
}
