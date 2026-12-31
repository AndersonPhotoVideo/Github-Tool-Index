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
    // The router saves a fetched list in its cache folder, so this test gets
    // its own and never touches the real %LOCALAPPDATA%\ToolShelf.
    let cache = std::env::temp_dir().join(format!("toolshelf-both-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    let mut http = tokio::process::Command::new(bin);
    http.args(["--http", "--port", &port.to_string()])
        .env("TOOLSHELF_CACHE", &cache)
        .env_remove("TOOLSHELF_SKILLS_DIR")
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

    let mut stdio_cmd = tokio::process::Command::new(bin);
    stdio_cmd
        .env("TOOLSHELF_CACHE", &cache)
        .env_remove("TOOLSHELF_SKILLS_DIR");
    let client = ().serve(TokioChildProcess::new(stdio_cmd).expect("stdio spawn"))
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
    drop(client);
    let _ = std::fs::remove_dir_all(&cache);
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

/// A stdio router that reads only the folders the test made.
async fn own_router(
    list: &std::path::Path,
    cache: &std::path::Path,
    skills_dir: Option<&std::path::Path>,
) -> rmcp::service::RunningService<rmcp::RoleClient, ()> {
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_ToolShelfRouter"));
    command
        .env("TOOLSHELF_JSONL", list)
        .env("TOOLSHELF_CACHE", cache)
        .env_remove("TOOLSHELF_SKILLS_DIR");
    if let Some(dir) = skills_dir {
        command.env("TOOLSHELF_SKILLS_DIR", dir);
    }
    ().serve(TokioChildProcess::new(command).expect("stdio spawn"))
        .await
        .expect("stdio client")
}

fn names_of(list: &Value) -> Vec<String> {
    list.as_array()
        .map(|rows| {
            rows.iter()
                .map(|row| row["name"].as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// A skill that is only in the person's own folders is found, chosen and
/// loaded from disk, by its name and by its folder name.
#[tokio::test]
async fn an_own_skill_is_found_chosen_recommended_and_read_from_disk() {
    let root = std::env::temp_dir().join(format!("toolshelf-myskills-rt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (cache, skills, extra) = (root.join("cache"), root.join("skills"), root.join("extra"));
    std::fs::create_dir_all(&cache).unwrap();
    let list = root.join("list.jsonl");
    write_jsonl(&list, &["Alpha", "Beta"]);
    let polish = skills.join("zebra-polish");
    std::fs::create_dir_all(polish.join("scripts")).unwrap();
    std::fs::write(
        polish.join("SKILL.md"),
        "---\nname: Zebra Lacquer Polish\ndescription: Polish zebra lacquer on antique furniture with a soft cloth.\n---\n# Zebra polish\n\nUse the cloth in small circles.\n",
    )
    .unwrap();
    std::fs::write(polish.join("scripts").join("shine.py"), "print('shine')\n").unwrap();
    std::fs::create_dir_all(skills.join("plain-folder")).unwrap();
    std::fs::write(
        skills.join("plain-folder").join("SKILL.md"),
        "# Plain\n\nRepair a moth trap in a garden shed.\n",
    )
    .unwrap();
    // A second folder, saved the way the app saves it.
    let glaze = extra.join("glaze");
    std::fs::create_dir_all(&glaze).unwrap();
    std::fs::write(
        glaze.join("SKILL.md"),
        "---\nname: Pottery Glaze Chemist\ndescription: Mix pottery glaze recipes from oxides.\n---\n",
    )
    .unwrap();
    std::fs::write(
        cache.join("my-skills.json"),
        shelf_core::add_folder("", &extra),
    )
    .unwrap();

    let client = own_router(&list, &cache, Some(&skills)).await;

    let found = payload(&call(&client, "search_tools", json!({"query": "zebra lacquer polish"})).await);
    let hit = found["tools"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["name"] == "Zebra Lacquer Polish"))
        .cloned()
        .unwrap_or_else(|| panic!("search_tools did not list the own skill: {found}"));
    assert_eq!(hit["yours"], json!(true), "{hit}");
    assert!(hit["local_path"].as_str().unwrap_or("").contains("zebra-polish"), "{hit}");

    let routed = payload(&call(&client, "route_tool", json!({"query": "polish zebra lacquer on old furniture"})).await);
    assert_eq!(routed["picks"][0]["name"], "Zebra Lacquer Polish", "{routed}");
    assert_eq!(routed["picks"][0]["yours"], json!(true), "{routed}");
    assert_eq!(routed["picks"][0]["kind"], "skill", "{routed}");

    let one = payload(&call(&client, "get_tool", json!({"name": "Zebra Lacquer Polish"})).await);
    assert_eq!(one["yours"], json!(true), "{one}");
    assert_eq!(one["category"], "My skills", "{one}");

    for name in ["Zebra Lacquer Polish", "zebra-polish"] {
        let skill = payload(&call(&client, "read_skill", json!({"name": name})).await);
        assert_eq!(skill["ok"], json!(true), "{name}: {skill}");
        assert_eq!(skill["source"], "local", "{name}: {skill}");
        assert!(skill["text"].as_str().unwrap_or("").contains("small circles"), "{skill}");
        let files = names_or_strings(&skill["files"]);
        assert!(files.contains(&"scripts/shine.py".to_string()), "that folder's files: {files:?}");
        assert!(files.contains(&"SKILL.md".to_string()), "{files:?}");
        assert!(!files.iter().any(|file| file.contains("plain-folder")), "{files:?}");
    }
    let plain = payload(&call(&client, "read_skill", json!({"name": "plain-folder"})).await);
    assert_eq!(plain["ok"], json!(true), "{plain}");
    assert_eq!(plain["source"], "local", "{plain}");
    let saved = payload(&call(&client, "read_skill", json!({"name": "glaze"})).await);
    assert_eq!(saved["ok"], json!(true), "a skill from a saved folder: {saved}");
    assert_eq!(saved["source"], "local", "{saved}");

    let picks = payload(&call(&client, "recommend_skills", json!({"goal": "polish zebra lacquer on antique furniture"})).await);
    assert_eq!(picks["picks"][0]["name"], "Zebra Lacquer Polish", "{picks}");
    assert_eq!(picks["picks"][0]["yours"], json!(true), "{picks}");
    assert!(picks["picks"][0]["local_path"].as_str().unwrap_or("").contains("zebra-polish"), "{picks}");
    assert!(picks["picks"][0]["why"].as_str().unwrap_or("").contains("zebra"), "{picks}");
    assert!(picks["how_to_add"].as_array().is_some_and(|steps| steps.len() >= 4), "{picks}");
    assert!(picks["picks"].as_array().unwrap().len() <= 8);
    assert!(picks["picks"][0]["in_project"].is_null(), "no project given: {picks}");
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    let with_project = payload(
        &call(
            &client,
            "recommend_skills",
            json!({"goal": "polish zebra lacquer on antique furniture", "project_path": project}),
        )
        .await,
    );
    assert_eq!(with_project["picks"][0]["in_project"], "no", "{with_project}");
    assert_eq!(
        std::fs::read_dir(&project).unwrap().count(),
        0,
        "the router wrote nothing into the project"
    );
    assert!(
        !names_of(&picks["picks"]).iter().any(|name| name == "Alpha"),
        "a tool is not a skill: {picks}"
    );

    let cats = payload(&call(&client, "list_categories", json!({})).await);
    let mine = cats["categories"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["name"] == "My skills"))
        .cloned()
        .unwrap_or_else(|| panic!("no My skills category: {cats}"));
    assert_eq!(mine["count"], json!(3), "{cats}");
    drop(client);
    let _ = std::fs::remove_dir_all(&root);
}

fn names_or_strings(list: &Value) -> Vec<String> {
    list.as_array()
        .map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// With no skills folder set, nothing about the shelf changes.
#[tokio::test]
async fn with_no_skills_folder_the_shelf_is_the_same_as_before() {
    let root = std::env::temp_dir().join(format!("toolshelf-noskills-rt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let cache = root.join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    let list = root.join("list.jsonl");
    write_jsonl(&list, &["Alpha", "Beta"]);

    let client = own_router(&list, &cache, None).await;
    let cats = payload(&call(&client, "list_categories", json!({})).await);
    assert_eq!(
        cats["categories"],
        json!([{ "name": "Coding", "count": 2 }]),
        "no My skills category, same total: {cats}"
    );
    let missing = payload(&call(&client, "get_tool", json!({"name": "Zebra Lacquer Polish"})).await);
    assert!(missing["error"].is_string(), "{missing}");
    let alpha = payload(&call(&client, "get_tool", json!({"name": "Alpha"})).await);
    assert!(alpha["yours"].is_null(), "nothing is marked yours: {alpha}");
    assert!(alpha["local_path"].is_null(), "{alpha}");
    let routed = payload(&call(&client, "route_tool", json!({"query": "Alpha", "top_k": 3})).await);
    assert!(!routed.to_string().contains("yours"), "{routed}");
    let picks = payload(&call(&client, "recommend_skills", json!({"goal": "polish zebra lacquer"})).await);
    assert_eq!(picks["picks"], json!([]), "{picks}");
    assert!(picks["note"].as_str().unwrap_or("").contains("gap"), "{picks}");
    drop(client);

    // An empty folder, or one that is not there, is the same as none.
    std::fs::create_dir_all(root.join("empty")).unwrap();
    for dir in [root.join("empty"), root.join("not-there")] {
        let client = own_router(&list, &cache, Some(&dir)).await;
        let cats = payload(&call(&client, "list_categories", json!({})).await);
        assert_eq!(cats["categories"], json!([{ "name": "Coding", "count": 2 }]), "{cats}");
        drop(client);
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// An own skill whose name is also the name of an app on the shelf is its own
/// entry. The app stays an app, and both can be reached.
#[tokio::test]
async fn an_own_skill_named_like_an_app_does_not_mark_or_replace_the_app() {
    let root = std::env::temp_dir().join(format!("toolshelf-clash-rt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (cache, skills) = (root.join("cache"), root.join("skills"));
    std::fs::create_dir_all(&cache).unwrap();
    let list = root.join("list.jsonl");
    std::fs::write(
        &list,
        concat!(
            "{\"name\":\"Zed Box\",\"repo\":\"example/zed-box\",\"category\":\"Coding\",\"summary\":\"Zed Box is a desktop app that folds paper cranes\",\"description\":\"Zed Box is a desktop app that folds paper cranes\",\"keywords\":[\"zed\",\"box\",\"paper\",\"cranes\"],\"topics\":[\"coding\"],\"kind\":\"app\",\"outcomes\":[\"coding\"]}\n",
            "{\"name\":\"Beta\",\"repo\":\"example/beta\",\"category\":\"Coding\",\"summary\":\"Beta helps with the job\",\"keywords\":[\"beta\"],\"topics\":[\"coding\"],\"kind\":\"tool\"}\n"
        ),
    )
    .unwrap();
    let folder = skills.join("zed-box");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("SKILL.md"),
        "---\nname: zed-box\ndescription: Fold paper cranes with the Zed Box app step by step.\n---\n# Zed Box skill\n\nCrease the paper twice.\n",
    )
    .unwrap();

    let client = own_router(&list, &cache, Some(&skills)).await;

    // The app is untouched: still an app, not yours, no local path.
    let app = payload(&call(&client, "get_tool", json!({"name": "Zed Box"})).await);
    assert_eq!(app["name"], "Zed Box", "{app}");
    assert_eq!(app["kind"], "app", "{app}");
    assert!(app["yours"].is_null() && app["local_path"].is_null(), "{app}");
    let guide = payload(&call(&client, "install_guide", json!({"name": "Zed Box"})).await);
    assert!(guide.to_string().contains("Zed Box"), "{guide}");
    assert!(!guide.to_string().contains("zed-box\\"), "the app's guide is not the skill's: {guide}");

    // The skill is its own entry, reached by its listed name.
    let listed = payload(&call(&client, "get_tool", json!({"name": "zed-box (your skill)"})).await);
    assert_eq!(listed["kind"], "skill", "{listed}");
    assert_eq!(listed["yours"], json!(true), "{listed}");

    // read_skill with the bare folder name loads the person's skill, not the app.
    for name in ["zed-box", "Zed Box", "zed-box (your skill)"] {
        let skill = payload(&call(&client, "read_skill", json!({"name": name})).await);
        assert_eq!(skill["ok"], json!(true), "{name}: {skill}");
        assert_eq!(skill["source"], "local", "{name}: {skill}");
        assert!(skill["text"].as_str().unwrap_or("").contains("Crease the paper twice"), "{name}: {skill}");
    }

    // Only the skill is ever recommended as a skill.
    let picks = payload(&call(&client, "recommend_skills", json!({"goal": "fold paper cranes"})).await);
    let names = names_of(&picks["picks"]);
    assert_eq!(names, ["zed-box (your skill)"], "{picks}");
    assert_eq!(picks["picks"][0]["yours"], json!(true), "{picks}");

    // The list has both, and the app is not counted as My skills.
    let cats = payload(&call(&client, "list_categories", json!({})).await);
    let mine = cats["categories"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["name"] == "My skills"))
        .cloned()
        .unwrap_or_else(|| panic!("no My skills category: {cats}"));
    assert_eq!(mine["count"], json!(1), "{cats}");
    drop(client);
    let _ = std::fs::remove_dir_all(&root);
}
