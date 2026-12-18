use ara1951::grafico::grafico_svg;
use ara1951::nucleo::{atlas, demo, parse_input, region_counts, Filter, DISHES};
use ara1951::web::{serve_listener, PAGE, PORT};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_covers_all_dishes() {
    let a = demo();
    assert_eq!(a.items.len(), DISHES.len());
    assert_eq!(region_counts().iter().map(|c| c.1).sum::<usize>(), DISHES.len());
}

#[test]
fn filters_work() {
    let f = parse_input(r#"{"region":"asia","max_spice":3,"sort":"spice"}"#).unwrap();
    let a = atlas(&f);
    assert!(a.items.iter().all(|d| d.region == "asia" && d.spice <= 3));
    assert!(a.items.windows(2).all(|w| w[0].spice >= w[1].spice));
    let veg = atlas(&parse_input(r#"{"vegetarian_only":true}"#).unwrap());
    assert!(veg.items.iter().all(|d| d.vegetarian) && !veg.items.is_empty());
    let found = atlas(&parse_input(r#"{"search":"salvador"}"#).unwrap());
    assert_eq!(found.items.len(), 1);
    assert_eq!(found.items[0].name, "Acarajé");
    let none = atlas(&parse_input(r#"{"search":"zzzz"}"#).unwrap());
    assert!(none.items.is_empty());
}

#[test]
fn validation() {
    assert!(parse_input(r#"{"region":"moon"}"#).is_err());
    assert!(parse_input(r#"{"max_spice":9}"#).is_err());
    assert!(parse_input(r#"{"max_spice":2.5}"#).is_err());
    assert!(parse_input(r#"{"sort":"random"}"#).is_err());
    assert!(parse_input("{}").is_ok());
    let _ = Filter::default();
}

#[test]
fn grafico_deterministic_and_committed() {
    assert_eq!(grafico_svg(), grafico_svg());
    let committed = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg")).unwrap();
    assert_eq!(committed, grafico_svg());
}

#[test]
fn trilingual_page_and_readmes() {
    for key in ["tagline", "formTitle", "submit", "resultTitle", "region", "all", "americas", "europe", "asia", "africa", "maxSpice", "vegOnly", "yes", "no", "search", "sort", "sortName", "sortSpice", "sortPrice", "count", "vegCount", "avgSpice", "dish", "place", "base", "spice", "price", "origin", "corn", "wheat", "rice", "potato", "meat", "seafood", "legume", "sweet", "empty", "error"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {} must exist in en/pt/es", key);
    }
    assert!(PAGE.contains("data-lang=\"pt\"") && PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("<html lang=\"en\">"));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(
            format!("{}/{}", env!("CARGO_MANIFEST_DIR"), f)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(txt.contains(other), "{} must link {}", f, other);
        }
    }
}

fn request(port: u16, req: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn server_health_demo_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || serve_listener(listener));
    let health = request(port, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains(&format!("\"agente\":\"ara1951\"")));
    assert!(health.contains(&format!("\"porta\":{}", PORT)));
    let demo_resp = request(port, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo_resp.contains("Acarajé"));
    let body = r#"{"region":"africa"}"#;
    let post = request(port, &format!(
        "POST /api/atlas HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(), body));
    assert!(post.contains("Suya") && !post.contains("Acarajé"));
    let bad_body = r#"{"region":"moon"}"#;
    let bad = request(port, &format!(
        "POST /api/atlas HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}",
        bad_body.len(), bad_body));
    assert!(bad.contains("400"));
}
