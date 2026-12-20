mod app;
mod backend;
mod theme;

use crate::app::CasperApp;
use crate::backend::{CasperClient, CasperSidecar};
use crate::theme::{contrast_ratio, ThemeMode};
use gpui::{
    prelude::*, px, size, App, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions,
};
use std::env;
use std::process;

const APP_NAME: &str = "casper-gpui";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Default)]
struct CliArgs {
    version: bool,
    help: bool,
    smoke: bool,
    backend_url: Option<String>,
}

fn parse_args<I: IntoIterator<Item = String>>(iter: I) -> Result<CliArgs, String> {
    let mut parsed = CliArgs::default();
    let mut args = iter.into_iter().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => parsed.version = true,
            "--help" | "-h" => parsed.help = true,
            "--smoke" => parsed.smoke = true,
            "--backend-url" => {
                let url = args
                    .next()
                    .ok_or_else(|| "Missing value for --backend-url".to_string())?;
                parsed.backend_url = Some(url);
            }
            other if other.starts_with("--backend-url=") => {
                parsed.backend_url = Some(other["--backend-url=".len()..].to_string());
            }
            unknown => return Err(format!("Unknown argument: {unknown}")),
        }
    }

    Ok(parsed)
}

fn print_usage() {
    println!(
        "{APP_NAME} {APP_VERSION} — Native GPU-accelerated GPUI desktop client for Casper\n\n\
         USAGE:\n\
         \t{APP_NAME} [OPTIONS]\n\n\
         OPTIONS:\n\
         \t--backend-url <URL>   Connect to an existing loopback Casper server (http://127.0.0.1:<port>)\n\
         \t--smoke               Run headless self-check (theme, loopback guard, optional live probe)\n\
         \t-V, --version         Print version and exit\n\
         \t-h, --help            Print help and exit"
    );
}

fn run_smoke(backend_url: Option<&str>) -> Result<(), String> {
    // 1. Verify themes toggle and maintain readable contrast.
    let ghost = ThemeMode::Ghost;
    let light = ghost.toggle();
    assert_eq!(light, ThemeMode::Light);
    assert_eq!(light.toggle(), ThemeMode::Ghost);
    if contrast_ratio(ghost.colors().text, ghost.colors().bg) < 7.0 {
        return Err("Ghost theme contrast check failed".to_string());
    }
    if contrast_ratio(light.colors().text, light.colors().bg) < 7.0 {
        return Err("Light theme contrast check failed".to_string());
    }

    // 2. Verify loopback-only client security guard.
    CasperClient::from_url("http://127.0.0.1:8731")?;
    if CasperClient::from_url("http://example.com:8731").is_ok() {
        return Err("Loopback guard failed to reject non-loopback host".to_string());
    }

    // 3. Optional live backend probe when --backend-url is supplied.
    if let Some(url) = backend_url {
        let client = CasperClient::from_url(url)?;
        let opts = client.fetch_options()?;
        if opts.structures.is_empty() {
            return Err("Live /api/options returned zero structures".to_string());
        }
    }

    println!("OK {APP_NAME} {APP_VERSION}");
    Ok(())
}

fn main() {
    let cli = match parse_args(env::args()) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}");
            process::exit(2);
        }
    };

    if cli.help {
        print_usage();
        return;
    }

    if cli.version {
        println!("{APP_NAME} {APP_VERSION}");
        return;
    }

    if cli.smoke {
        if let Err(err) = run_smoke(cli.backend_url.as_deref()) {
            eprintln!("FAIL {APP_NAME} {APP_VERSION}: {err}");
            process::exit(1);
        }
        return;
    }

    let (_sidecar_guard, client): (Option<CasperSidecar>, CasperClient) =
        if let Some(url) = cli.backend_url.as_deref() {
            match CasperClient::from_url(url) {
                Ok(c) => (None, c),
                Err(err) => {
                    eprintln!("error: {err}");
                    process::exit(2);
                }
            }
        } else {
            match CasperSidecar::launch() {
                Ok(sidecar) => {
                    let client = sidecar.client();
                    (Some(sidecar), client)
                }
                Err(err) => {
                    eprintln!("error: {err}");
                    process::exit(1);
                }
            }
        };

    Application::new().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);

        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some(APP_NAME.to_string()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Casper — The Friendly Ghostwriter (GPUI)".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| CasperApp::new(client.clone())),
        )
        .expect("Failed to open Casper GPUI window");

        cx.activate(true);
    });
}
