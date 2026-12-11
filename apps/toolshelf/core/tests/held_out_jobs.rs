//! Held-out jobs: plain phrasings an agent sends mid-task, written apart from
//! the cases the router was tuned on. route_tool must put a right tool first,
//! and plan_stack must pick at least one right tool for each whole job.
//! A miss list is printed so a regression names the job it broke.

use shelf_core::{bundled_tools, plan_stack, relevant_order};

const ROUTE: &[(&str, &[&str])] = &[
    ("remove the background from a product photo", &["rembg"]),
    ("upscale a blurry low resolution photo", &["Real-ESRGAN"]),
    ("convert a png logo into an svg vector", &["Inkscape"]),
    ("batch resize a folder of jpgs to 1080px wide", &["ImageMagick"]),
    ("transcribe an mp3 interview to text", &["Whisper"]),
    ("download a youtube video", &["yt-dlp"]),
    ("cut and convert video files from the command line", &["FFmpeg"]),
    ("make a video with react code", &["Remotion", "Hyperframes"]),
    ("turn a long podcast video into short clips", &["AutoClip_mvp", "OpenMontage"]),
    ("generate a 3d mesh from a single image", &["TRELLIS.2"]),
    ("retopologize a messy 3d mesh into clean quads", &["Instant Meshes"]),
    ("estimate depth from a photo", &["Depth Anything V2"]),
    ("model and render a 3d scene", &["Blender"]),
    ("show a 3d model in a web page", &["three.js"]),
    ("make a 2d or 3d game", &["Godot"]),
    ("add physics to my game engine", &["Jolt Physics"]),
    ("pathfinding navmesh for game characters", &["Recast Navigation"]),
    ("scrape a website into markdown for an llm", &["Crawl4AI", "Firecrawl", "Scrapling"]),
    ("let an agent click around a website in a real browser", &["Browser Use", "Playwright MCP", "Puppeteer"]),
    ("automated end to end browser tests", &["Playwright MCP", "Puppeteer"]),
    ("run a local llm on my pc", &["Ollama", "LM Studio", "llama.cpp", "LocalAI"]),
    ("serve a model with high throughput on gpus", &["vLLM"]),
    ("one api for many llm providers", &["LiteLLM", "OpenRouter", "OmniRoute"]),
    ("vector database for embeddings", &["Qdrant", "Chroma", "Pinecone"]),
    ("rag over my company documents", &["RAGFlow", "LlamaIndex", "LightRAG", "GraphRAG", "Onyx"]),
    ("evaluate my rag pipeline quality", &["RAGAS"]),
    ("build an mcp server in typescript", &["MCP TypeScript SDK"]),
    ("build an mcp server in python", &["MCP Python SDK"]),
    ("connect claude to figma designs", &["Figma MCP"]),
    // Both are Unreal MCP servers; EngineWire is the larger, active one.
    ("control unreal engine from an ai agent", &["Unreal MCP", "EngineWire"]),
    ("automate tasks between apps without code", &["n8n", "Zapier"]),
    ("postgres database with auth for my app", &["Supabase"]),
    ("take card payments on my website", &["Stripe"]),
    ("self host my apps like vercel or heroku", &["Coolify"]),
    ("build a desktop app with a web ui", &["Tauri"]),
    ("build a chrome extension", &["WXT"]),
    ("build a discord bot", &["discord.js"]),
    ("encrypted backups of my files", &["restic"]),
    ("detect faces in a photo", &["OpenCV"]),
    ("read text from a scanned image", &["PaddleOCR"]),
    ("edit merge and split pdf files", &["Stirling PDF"]),
    ("make a powerpoint deck from a document", &["ppt-master", "Presenton"]),
    ("privacy friendly website analytics", &["Plausible"]),
    ("send a newsletter to my mailing list", &["listmonk"]),
    ("schedule social media posts", &["Postiz"]),
    ("booking page for meetings", &["Cal.com"]),
    ("scan my web app for vulnerabilities", &["Nuclei", "Shannon", "Strix", "PentAGI"]),
    ("find leaked api keys in my git repo", &["TruffleHog"]),
    ("scan open ports on my network", &["Nmap", "RustScan"]),
    ("intercept and inspect http traffic from my app", &["mitmproxy", "Burp Suite"]),
    ("reverse engineer a binary", &["Ghidra"]),
    ("find social accounts by username", &["Sherlock"]),
    ("watch a web page for changes", &["changedetection.io"]),
    ("clone my voice locally", &["VoiceStudio"]),
    ("generate images locally with node workflows", &["ComfyUI", "Fooocus"]),
    ("swap a face in a video", &["FaceFusion"]),
    ("index my codebase so the agent understands it", &["Graphify", "Codebase Memory MCP", "Code Review Graph"]),
    ("give claude code memory across sessions", &["Claude-Mem"]),
    ("test driven development for my coding agent", &["tdd-guard", "superpowers"]),
    ("make my frontend look less like ai slop", &["Impeccable", "taste-skill", "Hallmark", "UI/UX Pro Max"]),
    ("animate elements on a web page", &["GSAP", "React Bits"]),
    ("charts and dashboard components in react", &["Tremor"]),
    ("write a new agent skill", &["skill-creator"]),
    ("work with github issues and pull requests from the terminal", &["GitHub CLI"]),
    ("check english grammar offline", &["harper"]),
    ("analyze stock market with ai agents", &["TradingAgents", "Vibe Trading", "AutoHedge", "Fincept Terminal"]),
    ("crm for my small business", &["trycompai/crm"]),
    ("meeting notes taker", &["meetily"]),
    ("manage passwords and secrets", &["Bitwarden"]),
    ("terrain for godot", &["Terrain3D", "Voxel Tools"]),
    ("particle effects for a game", &["Effekseer"]),
    ("run several coding agents in parallel", &["claude-squad", "herdr", "gastown", "Paperclip", "Orca"]),
];

const PLAN: &[(&str, &[&str])] = &[
    ("build a saas website with login, payments and a database", &["Supabase", "Stripe"]),
    ("make a youtube shorts channel from my long videos", &["yt-dlp", "FFmpeg", "AutoClip_mvp", "OpenMontage", "Whisper"]),
    ("build a 3d character from a drawing and animate it", &["TRELLIS.2", "Blender"]),
    ("pentest my own web app", &["Nuclei", "Shannon", "Strix", "Burp Suite"]),
    // Dify builds RAG chatbots; Open Generative AI is an AI image studio;
    // agenticSeek describes itself as a fully local, private assistant.
    ("build a rag chatbot over my pdfs", &["Dify", "RAGFlow", "LlamaIndex", "Qdrant", "Chroma", "LightRAG", "Stirling PDF", "PaddleOCR"]),
    ("build a web scraper that saves to a database", &["Crawl4AI", "Scrapy", "Scrapling", "Firecrawl"]),
    ("build a small godot game", &["Godot"]),
    ("build an mcp server for claude", &["MCP TypeScript SDK", "MCP Python SDK"]),
    ("make a product photo shoot with ai images", &["Open Generative AI", "ComfyUI", "rembg", "Real-ESRGAN", "Fooocus"]),
    ("build a windows desktop app", &["Tauri"]),
    ("newsletter business with a landing page", &["listmonk"]),
    ("local private ai assistant on my pc", &["agenticSeek", "Ollama", "Open WebUI", "LM Studio", "llama.cpp"]),
    // The site is the wrapper. The job is the cutout, so the plan must name a cutout tool.
    ("build a website that removes the background from product photos", &["rembg"]),
];

#[test]
fn held_out_jobs_find_the_right_tool() {
    let tools = bundled_tools();
    let mut route_hits = 0;
    let mut misses = Vec::new();
    for (query, want) in ROUTE {
        let order = relevant_order(&tools, query);
        let got: Vec<&str> = order.iter().take(3).map(|i| tools[*i].name.as_str()).collect();
        if got.first().is_some_and(|top| want.contains(top)) {
            route_hits += 1;
        } else {
            misses.push(format!("route {query:?}: got {got:?}, want {want:?}"));
        }
    }
    let mut plan_hits = 0;
    for (goal, want) in PLAN {
        let plan = plan_stack(&tools, goal, None);
        let picks: Vec<&str> = plan.roles.iter().map(|role| role.pick.as_str()).collect();
        if picks.iter().any(|pick| want.contains(pick)) {
            plan_hits += 1;
        } else {
            misses.push(format!("plan {goal:?}: got {picks:?}, want any of {want:?}"));
        }
    }
    println!("route top-1 {route_hits}/{}  plan {plan_hits}/{}", ROUTE.len(), PLAN.len());
    for miss in &misses {
        println!("  MISS {miss}");
    }
    // At least 90% of single-tool jobs and all but one of the whole jobs.
    assert!(route_hits * 10 >= ROUTE.len() * 9, "route top-1 {route_hits}/{}", ROUTE.len());
    assert!(plan_hits + 1 >= PLAN.len(), "plan {plan_hits}/{}", PLAN.len());
}
