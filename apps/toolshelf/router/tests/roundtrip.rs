use rmcp::model::CallToolRequestParams;
use rmcp::transport::child_process::TokioChildProcess;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::ServiceExt;
use serde_json::{json, Value};
use std::process::Stdio; // used by the http child

fn arguments(value: Value) -> serde_json::Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

async fn call(client: &rmcp::service::Peer<rmcp::RoleClient>, name: &str, value: Value) -> String {
    let result = client
        .call_tool(CallToolRequestParams::new(name.to_string()).with_arguments(arguments(value)))
        .await
        .unwrap_or_else(|err| panic!("{name}: {err}"));
    serde_json::to_string(&result).unwrap_or_default()
}

#[tokio::test]
async fn both_transports_route_and_plan() {
    let port = 8797u16;
    let bin = env!("CARGO_BIN_EXE_ToolShelfRouter");
    let mut http = tokio::process::Command::new(bin);
    http.args(["--http", "--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = http.spawn().expect("start http router");
    let mut ready = false;
    for _ in 0..40 {
        if child.try_wait().ok().flatten().is_some() {
            break;
        }
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert!(ready, "router did not open the port");

    let client = ()
        .serve(StreamableHttpClientTransport::from_uri(format!(
            "http://127.0.0.1:{port}/mcp"
        )))
        .await
        .expect("http client");
    let photo = call(
        &client,
        "route_tool",
        json!({"query": "turn a photo into a 3D model", "top_k": 5}),
    )
    .await;
    println!("HTTP PHOTO {photo}");
    assert!(photo.contains("TRELLIS.2"), "{photo}");
    let voice = call(
        &client,
        "search_tools",
        json!({"query": "make a voice clone", "topic": "voice", "top_k": 5}),
    )
    .await;
    println!("HTTP VOICE {voice}");
    assert!(
        voice.contains("Whisper") || voice.contains("VTuber") || voice.contains("HeyGem"),
        "{voice}"
    );
    let trade = call(
        &client,
        "route_tool",
        json!({"query": "trade stocks with AI", "top_k": 5}),
    )
    .await;
    println!("HTTP TRADE {trade}");
    assert!(
        trade.contains("Trading") || trade.contains("OpenChart") || trade.contains("AutoHedge"),
        "{trade}"
    );
    let red = call(
        &client,
        "plan_stack",
        json!({"goal": "red team my web app"}),
    )
    .await;
    println!("HTTP RED {red}");
    assert!(red.contains("authorized"), "{red}");
    assert!(red.contains("Semgrep"), "{red}");
    let site = call(&client, "plan_stack", json!({"goal": "build a website"})).await;
    println!("HTTP SITE {site}");
    assert!(
        site.contains("Figma") || site.contains("Supabase") || site.contains("Coolify"),
        "{site}"
    );
    drop(client);
    let _ = child.kill().await;

    let client =
        ().serve(TokioChildProcess::new(tokio::process::Command::new(bin)).expect("stdio spawn"))
            .await
            .expect("stdio client");
    let photo = call(
        &client,
        "route_tool",
        json!({"query": "turn a photo into a 3D model"}),
    )
    .await;
    println!("STDIO PHOTO {photo}");
    assert!(photo.contains("TRELLIS.2"), "{photo}");
}

fn write_jsonl(path: &std::path::Path, names: &[&str]) {
    let mut body = String::new();
    for name in names {
        body.push_str(&format!(
            "{{\"name\":\"{name}\",\"repo\":\"example/{name}\",\"category\":\"Coding\",\"summary\":\"{name} helps with the job\",\"description\":\"{name} is for the task\",\"keywords\":[\"{name}\"],\"topics\":[\"coding\"],\"kind\":\"tool\",\"outcomes\":[\"coding\"]}}\n"
        ));
    }
    std::fs::write(path, body).unwrap();
}

async fn expect_answers(client: &rmcp::service::Peer<rmcp::RoleClient>, probe: &str) {
    let plan = call(
        client,
        "plan_stack",
        json!({"goal": "build a small coding tool"}),
    )
    .await;
    println!("MISMATCH PLAN {plan}");
    assert!(plan.contains("build a small coding tool"), "{plan}");
    assert!(!plan.contains("assertion failed"), "{plan}");
    let route = call(client, "route_tool", json!({"query": probe, "top_k": 3})).await;
    println!("MISMATCH ROUTE {route}");
    assert!(route.contains(probe), "{route}");
    let search = call(client, "search_tools", json!({"query": probe, "top_k": 3})).await;
    println!("MISMATCH SEARCH {search}");
    assert!(search.contains(probe), "{search}");
    let one = call(client, "get_tool", json!({"name": probe})).await;
    println!("MISMATCH GET {one}");
    assert!(one.contains(probe), "{one}");
    let cats = call(client, "list_categories", json!({})).await;
    println!("MISMATCH CATS {cats}");
    assert!(
        cats.contains("Coding") || cats.contains("categories"),
        "{cats}"
    );
}

#[tokio::test]
async fn a_different_list_size_answers_on_both_transports() {
    let root = std::env::temp_dir().join(format!("toolshelf-mismatch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("skills").join("shelf-probe")).unwrap();
    std::fs::write(
        root.join("skills").join("shelf-probe").join("SKILL.md"),
        "# Shelf probe\n\nUse this skill when the list size changed.\n",
    )
    .unwrap();
    let fewer = root.join("fewer.jsonl");
    let more = root.join("more.jsonl");
    write_jsonl(&fewer, &["Alpha", "Shelf Probe"]);
    let bundled = include_str!("../../../../tools.jsonl");
    let mut larger = bundled.to_string();
    if !larger.ends_with('\n') {
        larger.push('\n');
    }
    larger.push_str("{\"name\":\"Shelf Probe\",\"repo\":\"example/shelf-probe\",\"category\":\"Coding\",\"summary\":\"Shelf Probe helps with the job\",\"description\":\"Shelf Probe is for the task\",\"keywords\":[\"Shelf Probe\"],\"topics\":[\"coding\"],\"kind\":\"tool\",\"outcomes\":[\"coding\"]}\n");
    std::fs::write(&more, larger).unwrap();
    let bin = env!("CARGO_BIN_EXE_ToolShelfRouter");
    let port = 8804u16;

    let mut http = tokio::process::Command::new(bin);
    http.args(["--http", "--port", &port.to_string()])
        .env("TOOLSHELF_JSONL", &fewer)
        .env("TOOLSHELF_CACHE", root.join("cache-http"))
        .env("TOOLSHELF_SKILLS_DIR", root.join("skills"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = http.spawn().expect("start http router");
    let mut ready = false;
    for _ in 0..40 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert!(ready, "router did not open the port");
    let client = ()
        .serve(StreamableHttpClientTransport::from_uri(format!(
            "http://127.0.0.1:{port}/mcp"
        )))
        .await
        .expect("http client");
    expect_answers(&client, "Shelf Probe").await;
    let skill = call(&client, "read_skill", json!({"name": "Shelf Probe"})).await;
    println!("MISMATCH SKILL {skill}");
    assert!(
        skill.contains("Use this skill when the list size changed"),
        "{skill}"
    );
    let guide = call(&client, "install_guide", json!({"name": "Alpha"})).await;
    println!("MISMATCH GUIDE {guide}");
    assert!(
        guide.contains("does not install") || guide.contains("The router does not install"),
        "{guide}"
    );
    drop(client);
    let _ = child.kill().await;
    let stderr = child
        .wait_with_output()
        .await
        .map(|out| String::from_utf8_lossy(&out.stderr).to_string())
        .unwrap_or_default();
    assert!(!stderr.contains("assertion failed"), "{stderr}");

    let mut stdio_cmd = tokio::process::Command::new(bin);
    stdio_cmd
        .env("TOOLSHELF_JSONL", &more)
        .env("TOOLSHELF_CACHE", root.join("cache-stdio"))
        .env("TOOLSHELF_SKILLS_DIR", root.join("skills"))
        .stderr(Stdio::piped());
    let client =
        ().serve(TokioChildProcess::new(stdio_cmd).expect("stdio spawn"))
            .await
            .expect("stdio client");
    expect_answers(&client, "Shelf Probe").await;
    let skill = call(&client, "read_skill", json!({"name": "Shelf Probe"})).await;
    println!("STDIO SKILL {skill}");
    assert!(
        skill.contains("SKILL.md") || skill.contains("Use this skill when the list size changed"),
        "{skill}"
    );
    drop(client);
    let _ = std::fs::remove_dir_all(&root);
}

fn payload(raw: &str) -> Value {
    let outer: Value = serde_json::from_str(raw).unwrap_or_default();
    let text = outer["content"][0]["text"].as_str().unwrap_or("{}");
    serde_json::from_str(text).unwrap_or_default()
}

async fn http_session(port: u16) -> rmcp::service::RunningService<rmcp::RoleClient, ()> {
    ().serve(StreamableHttpClientTransport::from_uri(format!(
        "http://127.0.0.1:{port}/mcp"
    )))
    .await
    .expect("http client")
}

/// The shared list loads once per process, but each new session reads the
/// person's own shelf and On your PC marks as they are now.
#[tokio::test]
async fn a_new_http_session_sees_the_own_shelf_as_it_is_now() {
    let root = std::env::temp_dir().join(format!("toolshelf-own-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let cache = root.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    let list = root.join("list.jsonl");
    write_jsonl(&list, &["Alpha", "Beta"]);
    let bin = env!("CARGO_BIN_EXE_ToolShelfRouter");
    let port = 8806u16;
    let mut http = tokio::process::Command::new(bin);
    http.args(["--http", "--port", &port.to_string()])
        .env("TOOLSHELF_JSONL", &list)
        .env("TOOLSHELF_CACHE", &cache)
        .env("TOOLSHELF_SKILLS_DIR", root.join("skills"))
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let mut child = http.spawn().expect("start http router");
    let mut ready = false;
    for _ in 0..40 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert!(ready, "router did not open the port");

    let first = http_session(port).await;
    let own = payload(&call(&first, "get_tool", json!({"name": "own-probe"})).await);
    assert!(own["error"].is_string(), "not on the shelf yet: {own}");
    let alpha = payload(&call(&first, "get_tool", json!({"name": "Alpha"})).await);
    assert_eq!(alpha["on_pc"], json!(false), "{alpha}");
    drop(first);

    // The person adds a repo to their own shelf and marks Alpha as on their PC.
    let row: shelf_core::TrendRow =
        serde_json::from_value(json!({"repo": "example/own-probe", "about": "Own probe helps with the job"}))
            .unwrap();
    let line = shelf_core::own_entry(&row, "Dec 10, 2026", &[]);
    std::fs::write(cache.join("my-tools.jsonl"), shelf_core::add_own("", &line)).unwrap();
    std::fs::write(cache.join("on-this-pc.txt"), "Alpha\n").unwrap();

    let second = http_session(port).await;
    let own = payload(&call(&second, "get_tool", json!({"name": "own-probe"})).await);
    assert!(own["error"].is_null(), "the new session sees the own tool: {own}");
    assert_eq!(own["name"], json!("own-probe"), "{own}");
    assert_eq!(own["checked"], json!(false), "{own}");
    let alpha = payload(&call(&second, "get_tool", json!({"name": "Alpha"})).await);
    assert_eq!(alpha["on_pc"], json!(true), "{alpha}");
    drop(second);

    // The person removes it again and clears the mark.
    std::fs::write(
        cache.join("my-tools.jsonl"),
        shelf_core::remove_own(&shelf_core::add_own("", &line), "example/own-probe"),
    )
    .unwrap();
    std::fs::remove_file(cache.join("on-this-pc.txt")).unwrap();

    let third = http_session(port).await;
    let own = payload(&call(&third, "get_tool", json!({"name": "own-probe"})).await);
    assert!(own["error"].is_string(), "gone again: {own}");
    let alpha = payload(&call(&third, "get_tool", json!({"name": "Alpha"})).await);
    assert_eq!(alpha["on_pc"], json!(false), "{alpha}");
    drop(third);

    let _ = child.kill().await;
    let stderr = child
        .wait_with_output()
        .await
        .map(|out| String::from_utf8_lossy(&out.stderr).to_string())
        .unwrap_or_default();
    // Three sessions, one load of the shared list.
    assert_eq!(stderr.matches("router index from").count(), 1, "{stderr}");
    let _ = std::fs::remove_dir_all(&root);
}
