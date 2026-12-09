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
        if tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
    assert!(ready, "router did not open the port");

    let client = ()
        .serve(StreamableHttpClientTransport::from_uri(format!("http://127.0.0.1:{port}/mcp")))
        .await
        .expect("http client");
    let photo = call(&client, "route_tool", json!({"query": "turn a photo into a 3D model", "top_k": 5})).await;
    println!("HTTP PHOTO {photo}");
    assert!(photo.contains("TRELLIS.2"), "{photo}");
    let voice = call(&client, "search_tools", json!({"query": "make a voice clone", "topic": "voice", "top_k": 5})).await;
    println!("HTTP VOICE {voice}");
    assert!(voice.contains("Whisper") || voice.contains("VTuber") || voice.contains("HeyGem"), "{voice}");
    let trade = call(&client, "route_tool", json!({"query": "trade stocks with AI", "top_k": 5})).await;
    println!("HTTP TRADE {trade}");
    assert!(trade.contains("Trading") || trade.contains("OpenChart") || trade.contains("AutoHedge"), "{trade}");
    let red = call(&client, "plan_stack", json!({"goal": "red team my web app"})).await;
    println!("HTTP RED {red}");
    assert!(red.contains("authorized"), "{red}");
    assert!(red.contains("Semgrep"), "{red}");
    let site = call(&client, "plan_stack", json!({"goal": "build a website"})).await;
    println!("HTTP SITE {site}");
    assert!(site.contains("Figma") || site.contains("Supabase") || site.contains("Coolify"), "{site}");
    drop(client);
    let _ = child.kill().await;

    let client = ()
        .serve(TokioChildProcess::new(tokio::process::Command::new(bin)).expect("stdio spawn"))
        .await
        .expect("stdio client");
    let photo = call(&client, "route_tool", json!({"query": "turn a photo into a 3D model"})).await;
    println!("STDIO PHOTO {photo}");
    assert!(photo.contains("TRELLIS.2"), "{photo}");
}
