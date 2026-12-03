//! Against a tiny server on this machine: no internet. One test, ignored, asks GitHub.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;

use super::*;

/// Answers every connection with `response` and closes; the base address.
fn serve(response: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming().take(4) {
            let Ok(mut stream) = stream else { continue };
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while !request.ends_with(b"\r\n\r\n") && stream.read(&mut byte).is_ok_and(|n| n == 1) {
                request.push(byte[0]);
            }
            let _ = stream.write_all(response.as_bytes());
        }
    });
    format!("http://127.0.0.1:{port}/x")
}

const PAGE: &str = "HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc";
const MOVED: &str = "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/there\r\n\
                     Content-Length: 0\r\nConnection: close\r\n\r\n";
const MISSING: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const BROKEN: &str = "HTTP/1.1 503 No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const CUT: &str = "HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nabc";

fn web() -> WinHttpWeb {
    WinHttpWeb::new().unwrap()
}

/// A file name of this test in the temporary folder.
fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("fexarium-web-{}-{name}", std::process::id()))
}

#[test]
fn a_redirect_is_read_not_followed() {
    let found = web().redirect_of(&serve(MOVED)).unwrap();
    assert_eq!(found, Redirect::To("http://127.0.0.1:1/there".into()));
    assert_eq!(
        web().redirect_of(&serve(MISSING)).unwrap(),
        Redirect::NotFound
    );
    assert_eq!(
        web().redirect_of(&serve(PAGE)).unwrap(),
        Redirect::Other(200)
    );
}

#[test]
fn a_text_is_read_and_a_missing_one_is_none() {
    assert_eq!(web().text(&serve(PAGE), 10).unwrap(), Some("abc".into()));
    assert_eq!(web().text(&serve(MISSING), 10).unwrap(), None);
    assert!(web().text(&serve(PAGE), 2).is_err());
    assert!(web().text(&serve(BROKEN), 10).unwrap_err().contains("503"));
}

#[test]
fn a_download_is_written_and_hashed() {
    let dest = scratch("whole");
    let mut seen = Vec::new();
    let got = web()
        .download(&serve(PAGE), &dest, &mut |done, total| {
            seen.push((done, total))
        })
        .unwrap();
    assert_eq!(got.bytes, 3);
    assert_eq!(got.sha256[..2], [0xba, 0x78]);
    assert_eq!(seen.last(), Some(&(3, Some(3))));
    assert_eq!(std::fs::read(&dest).unwrap(), b"abc");
    std::fs::remove_file(&dest).unwrap();
}

#[test]
fn a_cut_download_is_an_error_and_leaves_no_file() {
    let dest = scratch("cut");
    assert!(web().download(&serve(CUT), &dest, &mut |_, _| {}).is_err());
    assert!(!dest.exists());
    assert!(web()
        .download(&serve(MISSING), &dest, &mut |_, _| {})
        .is_err());
    assert!(!dest.exists());
}

#[test]
fn nobody_listening_is_said_as_being_offline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let error = web()
        .text(&format!("http://127.0.0.1:{port}/x"), 10)
        .unwrap_err();
    assert!(error.contains("conexión"), "{error}");
}

#[test]
#[ignore = "asks the real GitHub"]
fn real_github_latest_of_spectrifex() {
    let url = fexarium_domain::release::urls::latest("israelazt/spectrifex");
    let Redirect::To(location) = web().redirect_of(&url).unwrap() else {
        panic!("no redirect");
    };
    assert!(location.contains("/releases/tag/v"), "{location}");
}
