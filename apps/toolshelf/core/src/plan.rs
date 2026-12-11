use crate::{does_other_job, fits_query, fused_ranked, mentions_query, shares_any_term, Tool};

/// A role in a stack or toolkit. Every pick is a tool already on the shelf.
#[derive(Clone, Debug)]
pub struct StackRole {
    pub role: String,
    pub pick: String,
    pub why: String,
    pub how_to_use: String,
    pub on_pc: bool,
    pub backup: Option<String>,
    pub confidence: f32,
    pub gap: bool,
}

#[derive(Clone, Debug)]
pub struct StackPlan {
    pub goal: String,
    pub scope_note: String,
    pub roles: Vec<StackRole>,
    pub gaps: Vec<String>,
    pub suggested_additions: Vec<String>,
    pub build_order: Vec<String>,
}

const KNOWN_MISSING: &[(&str, &[&str])] = &[
    (
        "Semgrep",
        &[
            "security", "red team", "pentest", "pen test", "audit", "scan",
        ],
    ),
    (
        "Trivy",
        &["security", "red team", "pentest", "dependency", "container"],
    ),
    ("gitleaks", &["security", "red team", "secret", "audit"]),
    (
        "OWASP ZAP",
        &["security", "red team", "pentest", "web app", "vuln"],
    ),
    (
        "garak",
        &["prompt injection", "llm", "agent security", "red team"],
    ),
    (
        "promptfoo",
        &["prompt injection", "llm", "agent security", "eval"],
    ),
];

/// Words that show up in almost every goal and must not count as a match.
const GENERIC: &[&str] = &[
    "app",
    "apps",
    "build",
    "make",
    "tool",
    "tools",
    "setup",
    "using",
    "want",
    "automate",
    "automation",
    "system",
    "workflow",
    "content",
    "local",
    "organize",
    "turn",
    "into",
    "track",
    "tracking",
];

/// Short tokens that are real technologies, not noise.
const SHORT_OK: &[&str] = &["3d", "mcp", "api", "os", "ui"];

/// Three-letter words that name a real job. "red" and "web" are not in here.
const KEEP3: &[&str] = &["pet", "rag", "llm", "tts"];

/// Words that match too many tools to justify a role on their own.
const WEAK: &[&str] = &[
    "team", "game", "data", "model", "server", "night", "media", "windows",
];

/// Hint anchors that are common enough to trust the meaning-search order.
const COMMON_ANCHOR: &[&str] = &[
    "design",
    "model",
    "server",
    "application",
    "testing",
    "windows",
    "desktop",
    "content",
    "system",
    "video",
    "photo",
    "local",
    "chat",
    "agent",
    "skill",
    "website",
    "social",
    "pipeline",
    "scraper",
    "trading",
    "deploy",
    "hosting",
    "character",
];

/// A part of a job. It runs only when the goal already says so.
/// `accept` lists phrases a fitting tool uses for this part. When that list
/// is empty, the longest specific word in `search` is the test, which is how
/// the original hints worked. `reject` drops a tool whose own focus is a
/// different job (a password vault is not an app database; a spyware check
/// is not an app scan).
struct Hint {
    any: &'static [&'static str],
    also: &'static [&'static str],
    search: &'static str,
    label: &'static str,
    accept: &'static [&'static str],
    also_focus: &'static [&'static str],
    reject: &'static [&'static str],
    /// Phrases that turn the hint off. "scrape Instagram" is not a social-posting job.
    unless: &'static [&'static str],
    security_only: bool,
}

const HINTS: &[Hint] = &[
    Hint {
        any: &[
            "red team",
            "pentest",
            "pen test",
            "security audit",
            "vuln",
            "vulnerability",
            "vulnerabilities",
            "security hole",
        ],
        also: &[],
        search: "web vulnerability scanner",
        label: "Web vulnerability scanning",
        accept: &[
            "vulnerability",
            "pentest",
            "penetration",
            "dast",
            "red team",
        ],
        also_focus: &[],
        reject: &["spyware", "password manager", "credential vault"],
        unless: &[],
        security_only: true,
    },
    Hint {
        any: &["red team", "secret", "security audit", "pentest"],
        also: &[],
        search: "leaked secret scanner",
        label: "Secret scanning",
        accept: &["secret", "leaked credential", "credential"],
        also_focus: &[],
        reject: &[
            "spyware",
            "password manager",
            "credential vault",
            "password recovery",
            "hash cracking",
        ],
        unless: &[],
        security_only: true,
    },
    Hint {
        any: &["red team", "pentest", "fuzz"],
        also: &[],
        search: "fuzzing",
        label: "Auth and API fuzzing",
        accept: &[],
        also_focus: &[],
        reject: &["spyware", "password manager", "credential vault"],
        unless: &[],
        security_only: true,
    },
    Hint {
        any: &[
            "red team",
            "prompt injection",
            "llm security",
            "agent security",
        ],
        also: &[],
        search: "prompt injection testing",
        label: "Prompt-injection testing",
        accept: &[],
        also_focus: &[],
        reject: &["spyware", "password manager"],
        unless: &[],
        security_only: true,
    },
    Hint {
        any: &["static", "sast", "code scan", "security audit"],
        also: &[],
        search: "static code security scan",
        label: "Static code scanning",
        accept: &[],
        also_focus: &[],
        reject: &["spyware", "password manager"],
        unless: &[],
        security_only: true,
    },
    Hint {
        any: &["website", "web site", "landing page"],
        also: &[],
        search: "website design",
        label: "Website design",
        accept: &["website design", "website builder"],
        also_focus: &[],
        reject: &["phishing", "face swap", "deepfake"],
        unless: &[
            "scrape",
            "scraper",
            "crawler",
            "database",
            "host",
            "deploy",
            "analytics",
            "dashboard",
            "vulnerability",
            "vulnerabilities",
            "pentest",
        ],
        security_only: false,
    },
    Hint {
        any: &["website", "web site", "landing page"],
        also: &[],
        search: "deploy hosting",
        label: "Website hosting",
        accept: &["paas", "deploy applications", "deploy apps"],
        also_focus: &[],
        reject: &["phishing", "notion", "kanban"],
        unless: &[
            "scrape",
            "scraper",
            "crawler",
            "database",
            "analytics",
            "dashboard",
            "vulnerability",
            "vulnerabilities",
            "pentest",
        ],
        security_only: false,
    },
    Hint {
        any: &["website", "web site"],
        also: &[],
        search: "website database and auth",
        label: "Website backend",
        accept: &["backend as a service", "app backend", "postgres"],
        also_focus: &[],
        reject: &[
            "password manager",
            "credential vault",
            "spyware",
            "sql injection",
            "database takeover",
        ],
        unless: &[
            "scrape",
            "scraper",
            "crawler",
            "host",
            "deploy",
            "analytics",
            "dashboard",
            "vulnerability",
            "vulnerabilities",
            "pentest",
        ],
        security_only: false,
    },
    Hint {
        any: &[
            "desktop app",
            "desktop application",
            "windows app",
            "double-click",
            "double click",
        ],
        also: &[],
        search: "desktop app framework",
        label: "Desktop app",
        accept: &["tauri", "electron", "wails", "desktop framework", "webview"],
        also_focus: &[],
        reject: &["local ai", "uncensored", "image generation", "chat app"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["scrape", "crawler", "scraper"],
        also: &[],
        search: "web scraper",
        label: "Scraper",
        accept: &[],
        also_focus: &["scraping", "crawler", "scraper"],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["pipeline"],
        also: &[],
        search: "data pipeline",
        label: "Data pipeline",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "shorts",
            "short clips",
            "clips",
            "highlights",
            "reels",
            "tiktok",
        ],
        also: &[],
        search: "turn long videos into short clips and highlights",
        label: "Short clips",
        accept: &["clipping", "clips", "highlight", "repurposing"],
        also_focus: &["video"],
        reject: &["face swap", "deepfake", "lora"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["video", "photo", "picture", "footage", "film"],
        also: &[],
        search: "video and photo editing",
        label: "Picture and video",
        accept: &[],
        also_focus: &["video", "photo", "image"],
        reject: &["face swap", "deepfake", "face manipulation", "particle"],
        unless: &[
            "marketing video",
            "promo",
            "explainer",
            "transcribe",
            "transcription",
            "website",
            "web site",
            "voice",
            "clone",
            "upscale",
            "upscaling",
            "background",
            "color grade",
            "color grading",
            "grade the color",
            "old photo",
            "sharper",
            "low resolution",
            "detect face",
            "faces in",
            "face detection",
            "generate",
            "ai image",
            "ai picture",
            "3d",
        ],
        security_only: false,
    },
    Hint {
        any: &[
            "voice clone",
            "clone a voice",
            "voice cloning",
            "clone voice",
        ],
        also: &[],
        search: "voice cloning",
        label: "Voice clone",
        accept: &["voice cloning", "voice clone"],
        also_focus: &[],
        reject: &["image editor", "photo editing"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "color grade",
            "color grading",
            "grade footage",
            "grade the color",
        ],
        also: &[],
        search: "color grading compositor",
        label: "Color grading",
        accept: &["compositing", "color grading", "color correction"],
        also_focus: &[],
        reject: &["lora", "influencer", "image editor"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "upscale",
            "upscaling",
            "super resolution",
            "old photo",
            "sharper",
            "low resolution",
        ],
        also: &[],
        search: "image upscaler",
        label: "Photo upscaling",
        accept: &["image upscaler", "super resolution", "real-esrgan"],
        also_focus: &[],
        reject: &["image generation", "text to image"],
        unless: &[],
        security_only: false,
    },
    // Cloning a voice is its own job: a dictation app also says "voice" and
    // "local", but it cannot speak in someone's voice.
    Hint {
        any: &["clone", "cloning", "cloned"],
        also: &["voice", "voices"],
        search: "voice cloning",
        label: "Voice cloning",
        accept: &["voice cloning", "voice clone"],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    // Clean quad topology, not a smaller triangle mesh: a mesh optimizer
    // simplifies and compresses but does not retopologize.
    Hint {
        any: &[
            "retopologize",
            "retopology",
            "retopo",
            "remesh",
            "remeshing",
            "quads",
        ],
        also: &[],
        search: "retopology quad remeshing",
        label: "Retopology",
        accept: &["retopology", "remeshing", "quad mesh", "retopo"],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "remove background",
            "background removal",
            "cut out the background",
        ],
        also: &[],
        search: "background removal",
        label: "Background removal",
        accept: &["background removal", "remove background", "rembg"],
        also_focus: &[],
        reject: &["image editor"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["animate", "animation"],
        also: &[],
        search: "character animation",
        label: "Animation",
        accept: &["rigging", "character animation", "skeletal"],
        also_focus: &[],
        reject: &[
            "vtuber",
            "live2d",
            "talking head",
            "portrait animation",
            "tool calling",
            // A C++ playback library (ozz-animation) is for an engine
            // programmer, not for a person animating a character.
            "animation runtime",
        ],
        unless: &["marketing video", "transcribe"],
        security_only: false,
    },
    Hint {
        any: &["book", "booking", "appointment"],
        also: &[],
        search: "appointment booking",
        label: "Booking",
        accept: &["booking", "scheduling", "appointment", "calendar"],
        also_focus: &[],
        reject: &["technical book", "book conversion", "pdf to skill"],
        unless: &["blog"],
        security_only: false,
    },
    Hint {
        any: &["dashboard", "sales data", "charts"],
        also: &[],
        search: "dashboard charts",
        label: "Dashboard",
        accept: &["dashboard", "charts"],
        also_focus: &[],
        reject: &["trading dashboard", "stock screener", "options chain"],
        unless: &["trading", "stock", "crypto"],
        security_only: false,
    },
    Hint {
        any: &["discord"],
        also: &[],
        search: "discord bot",
        label: "Discord bot",
        accept: &["discord bot", "discord.js", "discord"],
        also_focus: &[],
        reject: &["instagram"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["backup", "back up", "backups", "file backup"],
        also: &[],
        search: "file backup",
        label: "File backup",
        accept: &["file backup", "backup program"],
        also_focus: &[],
        reject: &["powerpoint", "presentation", "slides"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["payment", "payments", "checkout", "stripe", "credit card"],
        also: &[],
        search: "website payments",
        label: "Payments",
        accept: &["payment", "checkout", "stripe", "billing"],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "analytics",
            "pageview",
            "website traffic",
            "visit my site",
            "visitors",
        ],
        also: &[],
        search: "website analytics",
        label: "Analytics",
        accept: &["web analytics", "analytics", "pageview"],
        also_focus: &[],
        reject: &["trading dashboard"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["blog", "blog post", "copywriting"],
        also: &[],
        search: "marketing copywriting",
        label: "Writing",
        accept: &["copywriting", "blog"],
        also_focus: &[],
        reject: &["book conversion", "pdf to skill"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["3d character", "character model", "rig a character"],
        also: &[],
        search: "3d character model",
        label: "3D character",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["sprite"],
        also: &[],
        search: "game sprite sheet",
        label: "Game sprite",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["pet"],
        also: &[],
        search: "desktop pet",
        label: "Desktop pet",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["mcp"],
        also: &[],
        search: "mcp server",
        label: "MCP server",
        accept: &[],
        also_focus: &[],
        reject: &["context compression", "token optimization"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["skill", "claude"],
        also: &[],
        search: "claude skill",
        label: "Claude skill",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["chatbot", "chat bot", "customer chat"],
        also: &[],
        search: "chatbot builder",
        label: "Chatbot",
        accept: &[
            "chatbot",
            "chatbot builder",
            "chat widget",
            "embeddable chat",
        ],
        also_focus: &[],
        reject: &[
            "uncensored",
            "face swap",
            "image generation",
            "offline chat",
        ],
        unless: &["vector", "embedding"],
        security_only: false,
    },
    Hint {
        any: &["local chat", "ai chat", "chat app"],
        also: &[],
        search: "local ai chat",
        label: "Local chat",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &["chatbot", "website", "web site", "landing page"],
        security_only: false,
    },
    Hint {
        any: &[
            "social media",
            "instagram post",
            "cross-post",
            "schedule a post",
        ],
        also: &[],
        search: "schedule and post social media",
        label: "Social posting",
        accept: &[
            "scheduling",
            "cross-posting",
            "content calendar",
            "social media management",
        ],
        also_focus: &[],
        reject: &["username search", "osint"],
        unless: &["scrape", "scraper", "crawler", "download"],
        security_only: false,
    },
    Hint {
        any: &["trading", "trade", "stocks"],
        also: &[],
        search: "ai trading agent",
        label: "Trading",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["deploy", "host", "ship"],
        also: &[],
        search: "deploy and host an application",
        label: "Hosting and deploy",
        accept: &["self-hosting", "self-hosted", "paas", "deploy"],
        also_focus: &[],
        reject: &["job search", "job application", "resume"],
        unless: &["website", "web site", "landing page"],
        security_only: false,
    },
    Hint {
        any: &[
            "ai image",
            "ai images",
            "ai picture",
            "generate images",
            "text to image",
        ],
        also: &[],
        search: "ai image generation",
        label: "Image generation",
        accept: &["image generation", "text to image", "generative model"],
        also_focus: &[],
        reject: &[
            "image editor",
            "photo editing",
            "batch photo",
            "xiaohongshu",
        ],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "vectorize",
            "vector art",
            "into vectors",
            "into a vector",
            "into an svg",
        ],
        also: &[],
        search: "vectorize a logo",
        label: "Vector art",
        accept: &["vector editor", "svg", "logo"],
        also_focus: &[],
        reject: &["vector database", "vector store", "embedding"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["newsletter", "email newsletter", "mailing list"],
        also: &[],
        search: "email newsletter",
        label: "Newsletter",
        accept: &["newsletter", "mailing list"],
        also_focus: &[],
        reject: &["email client", "inbox"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["detect face", "face detection", "faces in", "find faces"],
        also: &[],
        search: "face detection",
        label: "Face detection",
        accept: &["face detection", "face detector", "detect faces"],
        also_focus: &[],
        reject: &["face swap", "image editor"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["vector", "embedding", "embeddings"],
        also: &[],
        search: "vector database",
        label: "Vector store",
        accept: &["vector database", "vector store", "embeddings"],
        also_focus: &[],
        reject: &["framework"],
        unless: &["logo", "svg", "vectorize", "into a vector"],
        security_only: false,
    },
    Hint {
        any: &["database", "postgres", "sqlite", "mysql"],
        also: &[],
        search: "application database",
        label: "Database",
        accept: &[
            "postgres",
            "backend as a service",
            "vector database",
            "embedding database",
            "relational database",
            "context database",
        ],
        also_focus: &[],
        reject: &[
            "sql injection",
            "database takeover",
            "curated lists",
            "learn by building",
            "interview prep",
            "code review",
        ],
        unless: &["vector store", "embeddings"],
        security_only: false,
    },
    Hint {
        any: &["crm"],
        also: &[],
        search: "customer relationship management",
        label: "CRM",
        accept: &["crm", "customer relationship"],
        also_focus: &[],
        reject: &["workflow automation"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["automate tasks", "between apps", "workflow automation"],
        also: &[],
        search: "workflow automation",
        label: "Workflow automation",
        accept: &["workflow automation", "connect apps", "node-based"],
        also_focus: &[],
        reject: &["penetration", "browser"],
        unless: &["backup", "backups", "posting", "social"],
        security_only: false,
    },
    Hint {
        any: &["local ai", "local model", "local llm", "run a local"],
        also: &[],
        search: "run llm locally",
        label: "Local model runner",
        accept: &["run llm locally", "local models"],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["search the web", "web search"],
        also: &[],
        search: "web search",
        label: "Web search",
        accept: &["web search", "search api"],
        also_focus: &[],
        reject: &["trading"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["slideshow", "presentation", "slide deck"],
        also: &[],
        search: "presentation slides",
        label: "Slides",
        accept: &["presentation", "powerpoint", "slides"],
        also_focus: &[],
        reject: &["trading"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["flowchart", "diagram"],
        also: &[],
        search: "diagram",
        label: "Diagram",
        accept: &["diagram"],
        also_focus: &[],
        reject: &["system design interview"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["agent"],
        also: &[],
        search: "tool calling agent",
        label: "Tool-calling agent",
        accept: &[],
        also_focus: &[],
        reject: &[],
        unless: &["search the web", "web search"],
        security_only: false,
    },
    Hint {
        any: &["game", "racing", "gameplay", "platformer"],
        also: &[],
        search: "game engine",
        label: "Game engine",
        accept: &["unreal engine", "game engine", "unity", "bevy", "godot"],
        also_focus: &[],
        reject: &["password manager", "spyware", "local ai"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["physics", "racing", "rigid body", "vehicle"],
        also: &[],
        search: "game physics",
        label: "Game physics",
        accept: &["physics engine", "game physics", "rigid body"],
        also_focus: &[],
        reject: &["cloth", "password manager", "spyware"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["3d", "webgl", "three.js"],
        also: &["website", "web site", "landing page", "web app"],
        search: "browser 3d three.js webgl",
        label: "3D on the web",
        accept: &["three.js", "webgl", "threejs"],
        also_focus: &["website", "web app", "landing page"],
        reject: &[],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["3d"],
        also: &[
            "website", "web site", "game", "racing", "asset", "photo", "picture", "image",
        ],
        search: "3d model generation",
        label: "3D assets",
        accept: &[
            "image to 3d",
            "image-to-3d",
            "3d generation",
            "3d assets",
            "textured mesh",
        ],
        also_focus: &[],
        reject: &["password manager", "spyware"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &[
            "marketing video",
            "promo video",
            "explainer",
            "short video",
            "faceless video",
        ],
        also: &[],
        search: "make a marketing video",
        label: "Marketing video",
        accept: &[
            "programmatic video",
            "video generation",
            "faceless",
            "shorts",
            "marketing video",
            "personalized video",
        ],
        also_focus: &[],
        reject: &["highlight", "physics engine", "caption removal"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["transcribe", "transcription", "speech to text"],
        also: &[],
        search: "transcribe speech",
        label: "Transcription",
        accept: &[
            "speech recognition",
            "transcription",
            "transcribe",
            "whisper",
        ],
        also_focus: &[],
        reject: &["caption removal"],
        unless: &[],
        security_only: false,
    },
    Hint {
        any: &["spyware", "stalkerware", "stalker"],
        also: &[],
        search: "spyware scanner",
        label: "Spyware check",
        accept: &["spyware", "stalkerware", "mercenary spyware"],
        also_focus: &[],
        reject: &[],
        unless: &[],
        security_only: false,
    },
];

fn why_line(tool: &Tool) -> String {
    let source = if !tool.description.is_empty() {
        tool.description.as_str()
    } else if let Some(line) = tool.use_cases.first() {
        line.as_str()
    } else {
        tool.summary.as_str()
    };
    let sentence = source.split(". ").next().unwrap_or(source).trim();
    if sentence.len() > 220 {
        format!("{}…", sentence.chars().take(217).collect::<String>())
    } else if sentence.ends_with('.') {
        sentence.to_string()
    } else {
        format!("{sentence}.")
    }
}

/// Said wherever an agent is handed a tool that is not from the checked list.
pub const UNCHECKED_NOTE: &str = "The person added this one themselves from GitHub trending. It has not been checked, so read its README and license before relying on it.";

fn how_to_use(tool: &Tool) -> String {
    let mut parts = vec![tool.how_used.clone()];
    if !tool.link.is_empty() {
        parts.push(format!("Page: {}", tool.link));
    } else if tool.repo.contains('/') {
        parts.push(format!("Repo: https://github.com/{}", tool.repo));
    }
    if tool.kind == "mcp" {
        parts.push(
            "This entry is an MCP server. Use the connection steps in its how-to line.".into(),
        );
    }
    if tool.on_pc {
        parts.push("Marked on this PC. No install path is stored in the index.".into());
    }
    if tool.unchecked {
        parts.push(UNCHECKED_NOTE.into());
    }
    parts.retain(|part| !part.is_empty());
    parts.join(" ")
}

fn confidence(score: f32, best: f32) -> f32 {
    if best <= 0.0 {
        return 0.0;
    }
    (score / best).clamp(0.0, 1.0)
}

fn goal_has(goal: &str, words: &[&str]) -> bool {
    words.iter().any(|word| {
        if word.contains(' ') || word.contains('-') {
            goal.contains(word)
        } else {
            goal.split(|c: char| !c.is_alphanumeric()).any(|token| {
                token == *word
                    || token.strip_prefix(word).is_some_and(|rest| {
                        matches!(rest, "s" | "es" | "ing" | "ed" | "er" | "ers")
                    })
            })
        }
    })
}

fn haystack(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.description.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.category.as_deref().unwrap_or(""),
    ]
    .join("\n")
    .to_lowercase()
}

fn contains_word(hay: &str, word: &str) -> bool {
    hay.split(|c: char| !c.is_alphanumeric())
        .any(|token| token == word)
}

fn distinctive_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() || words.iter().any(|seen: &String| seen == &word) {
            continue;
        }
        let keep = SHORT_OK.contains(&word.as_str())
            || KEEP3.contains(&word.as_str())
            || (word.len() >= 4 && !GENERIC.iter().any(|skip| *skip == word));
        if keep {
            words.push(word);
        }
    }
    words
}

/// False for a repo whose note says it was deleted. Such a tool can be
/// browsed, but it is never offered as something to use.
pub fn usable(tool: &Tool) -> bool {
    !tool
        .note
        .as_deref()
        .unwrap_or("")
        .to_lowercase()
        .contains("deleted")
}

fn word_hits(tool: &Tool, words: &[String]) -> usize {
    let hay = haystack(tool);
    let visual = tool
        .topics
        .iter()
        .any(|topic| topic == "3d" || topic == "pictures");
    words
        .iter()
        .filter(|word| {
            if WEAK.contains(&word.as_str()) {
                return false;
            }
            if *word == "3d" {
                return tool.topics.iter().any(|topic| topic == "3d");
            }
            if *word == "character"
                && words.iter().any(|other| other == "3d" || other == "sprite")
                && !visual
            {
                return false;
            }
            if SHORT_OK.contains(&word.as_str()) {
                return contains_word(&hay, word);
            }
            contains_word(&hay, word)
        })
        .count()
}

fn strong_words(words: &[String]) -> Vec<String> {
    let strong: Vec<String> = words
        .iter()
        .filter(|word| word.len() >= 5 || SHORT_OK.contains(&word.as_str()))
        .cloned()
        .collect();
    if strong.is_empty() {
        words.to_vec()
    } else {
        strong
    }
}

fn normalize_goal(goal: &str) -> String {
    goal.to_lowercase()
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text that says what the tool does. The shelf category is left out so a
/// broad filing such as "session extensions" cannot answer "Chrome extension".
fn deliver_blob(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.outcomes.join(" ").as_str(),
    ]
    .join("\n")
    .to_lowercase()
}

fn focus_blob(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.outcomes.join(" ").as_str(),
        tool.category.as_deref().unwrap_or(""),
    ]
    .join("\n")
    .to_lowercase()
}

fn contains_phrase(hay: &str, phrase: &str) -> bool {
    let phrase = phrase.to_lowercase();
    if phrase.contains(' ') || phrase.contains('.') || phrase.contains('-') {
        hay.contains(&phrase)
    } else {
        contains_word(hay, &phrase)
    }
}

fn security_topic(tool: &Tool) -> bool {
    tool.topics
        .iter()
        .any(|topic| topic == "safety" || topic == "testing")
}

fn hint_triggered(hint: &Hint, goal: &str) -> bool {
    goal_has(goal, hint.any)
        && (hint.also.is_empty() || goal_has(goal, hint.also))
        && !goal_has(goal, hint.unless)
}

/// A tool the planner already ruled out for this job. "animate a character"
/// is Blender, not a VTuber, even when the VTuber text says "animated character".
fn hint_rejects(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        hint_triggered(hint, &goal)
            && hint
                .reject
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase))
    })
}

/// The tool's own text matches what the active hint says the job needs,
/// such as "rigging" for "animate a character".
fn hint_accepts(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        hint_triggered(hint, &goal)
            && hint
                .accept
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase))
    })
}

/// The active hint rejects the tool for a phrase the job itself does not ask
/// for, the same test `hint_score` uses. "animate a character" rejects the
/// "animation runtime" library; "swap a face" keeps a face-swap tool.
/// Security-only hints are left out: their rejections keep password managers
/// out of pentest picks, not out of "manage passwords".
fn hint_rejects_unasked(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        !hint.security_only
            && hint_triggered(hint, &goal)
            && hint
                .reject
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase) && !goal.contains(phrase))
    })
}

/// Words that name the kind of job, not the subject of it. "instagram" is a
/// subject. "website" and "video" are not.
const NOT_SUBJECT: &[&str] = &[
    "website",
    "desktop",
    "windows",
    "video",
    "photo",
    "picture",
    "photos",
    "pictures",
    "security",
    "scraper",
    "scraping",
    "trading",
    "design",
    "hosting",
    "build",
    "short",
    "local",
    "business",
    "marketing",
    "application",
    "library",
    "engine",
    "racing",
    "posts",
    "post",
    "posting",
    "double",
    "click",
    "opens",
    "gallery",
    "make",
    "automate",
    "scrape",
    "convert",
    "format",
    "formats",
    "change",
    "resize",
    "social",
    "media",
    "transcribe",
    "caption",
    "captions",
    "holes",
    "small",
    "coding",
    "framework",
    "windows",
    "photographer",
    "wedding",
];

fn subject_words(goal: &str) -> Vec<String> {
    distinctive_words(goal)
        .into_iter()
        .filter(|word| word.len() >= 5 && !NOT_SUBJECT.iter().any(|skip| *skip == word))
        .collect()
}

fn set_aside(tool: &Tool) -> bool {
    let note = tool.note.as_deref().unwrap_or("").to_lowercase();
    [
        "defunct",
        "unmaintained",
        "inactive",
        "archived",
        "deleted",
        "dormant",
        "no longer maintained",
        "retired",
    ]
    .iter()
    .any(|word| note.contains(word))
}

fn word_in_focus(focus: &str, word: &str) -> bool {
    contains_word(focus, word)
        || (word.len() >= 4
            && focus.split(|c: char| !c.is_alphanumeric()).any(|token| {
                token
                    .strip_prefix(word)
                    .is_some_and(|rest| matches!(rest, "s" | "es" | "ing" | "ed" | "er" | "ers"))
            }))
}

/// When the goal names a subject that some shelf tools actually cover, a
/// generic role (a scraper, a video tool) has to be one of those tools.
fn prefer_subject(
    tools: &[Tool],
    focus: &[String],
    hits: Vec<ScoredHit>,
    hint: &Hint,
    goal: &str,
) -> Vec<ScoredHit> {
    let subjects = subject_words(goal);
    if subjects.is_empty() {
        return hits;
    }
    let mut specific = Vec::new();
    for (index, tool) in tools.iter().enumerate() {
        if !usable(tool) || set_aside(tool) {
            continue;
        }
        if !subjects
            .iter()
            .any(|word| word_in_focus(&focus[index], word))
        {
            continue;
        }
        let score = hint_score(&focus[index], "", hint, goal);
        // A fetcher pulls data in: a scraper, crawler, downloader, or API
        // wrapper. A backend that merely has an API is not one.
        let fetcher = focus[index].contains("scrap")
            || focus[index].contains("crawl")
            || focus[index].contains("download")
            || word_in_focus(&focus[index], "fetch")
            || word_in_focus(&focus[index], "wrapper");
        let mut bonus = 0;
        if hint.label == "Scraper" {
            if focus[index].contains("scrap")
                || focus[index].contains("download")
                || word_in_focus(&focus[index], "wrapper")
                || word_in_focus(&focus[index], "posts")
            {
                bonus += 3;
            }
            if focus[index].contains("analytics")
                || focus[index].contains("dashboard")
                || focus[index].contains("lora")
                || focus[index].contains("influencer")
            {
                bonus -= 5;
            }
        }
        if score > 0 || (hint.label == "Scraper" && fetcher) {
            specific.push(ScoredHit {
                index,
                score: score.max(1) + 4 + bonus,
                rank: 0,
            });
        }
    }
    if specific.is_empty() {
        return hits;
    }
    specific.sort_by(|a, b| b.score.cmp(&a.score).then(a.index.cmp(&b.index)));
    specific
}

fn hint_score(focus: &str, body: &str, hint: &Hint, goal: &str) -> i32 {
    for phrase in hint.reject {
        if contains_phrase(focus, phrase) && !goal.contains(phrase) {
            return -1;
        }
    }
    if !hint.accept.is_empty() {
        if hint.label == "Database" {
            if goal_has(goal, &["postgres"]) && !contains_phrase(focus, "postgres") {
                return -1;
            }
            if goal_has(goal, &["sqlite"])
                && !(contains_phrase(focus, "sqlite") && contains_phrase(focus, "database"))
            {
                return -1;
            }
            if goal_has(goal, &["mysql"]) && !contains_phrase(focus, "mysql") {
                return -1;
            }
            // OpenViking stores agent memory, not an application's own rows.
            if stores_app_data(goal)
                && contains_phrase(focus, "context database")
                && !contains_phrase(focus, "postgres")
                && !contains_phrase(focus, "backend as a service")
            {
                return -1;
            }
        }
        if hint.label == "Marketing video"
            && !goal.contains("launch")
            && !goal.contains("product demo")
            && contains_phrase(focus, "launch video")
        {
            return -1;
        }
        let mut score = 0;
        for phrase in hint.accept {
            if contains_phrase(focus, phrase) {
                let mut add = if phrase.len() >= 10 { 3 } else { 1 };
                if phrase.len() >= 6 && goal.contains(phrase) {
                    add += 3;
                }
                score += add;
            }
        }
        if score <= 0 {
            return -1;
        }
        if !hint.also_focus.is_empty()
            && !hint
                .also_focus
                .iter()
                .any(|phrase| contains_phrase(focus, phrase))
        {
            return -1;
        }
        return score;
    }
    let owned = strong_words(&distinctive_words(hint.search));
    let anchor = owned
        .iter()
        .max_by_key(|word| word.len())
        .cloned()
        .unwrap_or_default();
    let anchor_common = COMMON_ANCHOR.contains(&anchor.as_str());
    let hay = format!("{focus}\n{body}");
    let prompt_ok = !hint.search.contains("prompt injection") || contains_word(&hay, "prompt");
    if !hint.also_focus.is_empty()
        && !hint
            .also_focus
            .iter()
            .any(|phrase| contains_phrase(focus, phrase))
    {
        return -1;
    }
    if prompt_ok
        && (anchor.is_empty()
            || contains_word(&hay, &anchor)
            || (anchor_common && owned.iter().any(|word| contains_word(&hay, word))))
    {
        1
    } else {
        -1
    }
}

struct ScoredHit {
    index: usize,
    score: i32,
    rank: usize,
}

fn rank_hint(
    tools: &[Tool],
    focus: &[String],
    body: &[String],
    hint: &Hint,
    goal: &str,
    securityish: bool,
) -> Vec<ScoredHit> {
    let ranked = fused_ranked(tools, hint.search);
    let mut position = vec![usize::MAX; tools.len()];
    for (rank, row) in ranked.iter().enumerate() {
        position[row.index] = rank;
    }
    let mut hits = Vec::new();
    for (index, tool) in tools.iter().enumerate() {
        if !usable(tool) {
            continue;
        }
        if hint
            .accept
            .iter()
            .any(|phrase| *phrase == "tauri" || *phrase == "desktop framework")
            && tool.kind == "app"
        {
            continue;
        }
        if hint.security_only && securityish && !security_topic(tool) {
            continue;
        }
        let score = hint_score(&focus[index], &body[index], hint, goal);
        if score <= 0 {
            continue;
        }
        hits.push(ScoredHit {
            index,
            score,
            rank: position[index],
        });
    }
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.rank.cmp(&b.rank))
            .then(a.index.cmp(&b.index))
    });
    hits
}

fn focus_hits_for_hint(focus: &str, hint: &Hint) -> i32 {
    if !hint.accept.is_empty() {
        return hint
            .accept
            .iter()
            .filter(|phrase| contains_phrase(focus, phrase))
            .count() as i32;
    }
    let owned = distinctive_words(hint.search);
    owned
        .iter()
        .filter(|word| {
            contains_word(focus, word)
                || (word.len() >= 4
                    && focus
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|token| token.starts_with(word.as_str()) && token.len() > word.len()))
        })
        .count() as i32
}

fn push_role(
    roles: &mut Vec<StackRole>,
    role: &str,
    tool: &Tool,
    backup: Option<String>,
    confidence: f32,
) {
    if roles
        .iter()
        .any(|existing| existing.pick == tool.name || existing.role == role)
    {
        return;
    }
    roles.push(StackRole {
        role: role.to_string(),
        pick: tool.name.clone(),
        why: why_line(tool),
        how_to_use: how_to_use(tool),
        on_pc: tool.on_pc,
        backup,
        confidence,
        gap: false,
    });
}

fn suggested_additions(tools: &[Tool], securityish: bool) -> Vec<String> {
    let mut suggested = Vec::new();
    if !securityish {
        return suggested;
    }
    for (name, _) in KNOWN_MISSING {
        let present = tools.iter().any(|tool| {
            tool.name.eq_ignore_ascii_case(name)
                || tool.name.to_lowercase().contains(&name.to_lowercase())
        });
        if !present {
            suggested.push((*name).to_string());
        }
    }
    suggested
}

/// Words that name the product being asked for, not the verb and not a
/// filler. "mobile" is one. "build" and "application" are not.
fn outcome_nouns(goal: &str) -> Vec<String> {
    const VERBS: &[&str] = &[
        "build", "create", "develop", "make", "edit", "write", "scaffold", "design", "retouch",
        "automate", "check", "turn", "organize", "generate",
    ];
    const BROAD: &[&str] = &[
        "application",
        "system",
        "platform",
        "software",
        "project",
        "thing",
        "stuff",
        "setup",
    ];
    const STOP4: &[&str] = &[
        "with", "from", "your", "this", "that", "into", "over", "just", "also", "when", "what",
        "have", "they", "them", "then", "than", "some", "more", "only", "even", "each", "both",
        "same", "very", "well", "much", "many", "like", "want", "need", "help", "file", "tool",
    ];
    const SHORT_KEEP: &[&str] = &["pdf", "png", "jpg", "jpeg", "gif", "svg", "llm", "qr"];
    let mut words = distinctive_words(goal);
    for raw in goal.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if SHORT_KEEP.iter().any(|keep| *keep == word) && !words.iter().any(|seen| seen == &word) {
            words.push(word);
        }
    }
    words
        .into_iter()
        .filter(|word| {
            (word.len() >= 4 || SHORT_KEEP.iter().any(|keep| keep == word))
                && !VERBS.iter().any(|skip| skip == word)
                && !BROAD.iter().any(|skip| skip == word)
                && !STOP4.iter().any(|skip| skip == word)
                && !NOT_SUBJECT.iter().any(|skip| skip == word)
        })
        .collect()
}

fn outcome_hit(focus: &str, word: &str) -> bool {
    if word_in_focus(focus, word) {
        return true;
    }
    if word.len() >= 7 {
        let stem = &word[..6];
        return focus
            .split(|c: char| !c.is_alphanumeric())
            .any(|token| token.starts_with(stem) && token.len() > stem.len());
    }
    false
}

fn outcome_label(goal: &str) -> String {
    const LEAD: &[&str] = &[
        "build", "create", "develop", "make", "edit", "write", "scaffold", "design", "retouch",
        "a", "an", "the", "my", "our",
    ];
    let words: Vec<&str> = goal.split_whitespace().collect();
    let mut start = 0;
    while start < words.len() && LEAD.contains(&words[start]) {
        start += 1;
    }
    if start >= words.len() {
        return "This job".to_string();
    }
    let mut label = words[start..].join(" ");
    if let Some(first) = label.chars().next() {
        label.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    label
}

fn wants_a_builder(goal: &str) -> bool {
    let verb = goal_has(goal, &["build", "create", "develop", "scaffold", "write"])
        || (goal_has(goal, &["make"])
            && goal_has(goal, &["app", "server", "page", "website", "game", "bot"]));
    let product = goal.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        word == "app"
            || word == "application"
            || word == "server"
            || word == "page"
            || word == "website"
            || word == "game"
            || word == "bot"
            || word == "chatbot"
    });
    verb && product
}

fn is_builder(tool: &Tool, focus: &str) -> bool {
    tool.kind == "library"
        || contains_phrase(focus, "framework")
        || contains_phrase(focus, "sdk")
        || contains_phrase(focus, "builder")
        || contains_phrase(focus, "builds ")
        || contains_phrase(focus, "for building")
}

/// Drop hits that cannot deliver this part of the job. Returns the gap name
/// to use when nothing is left.
fn refine_hits(focus: &[String], hint: &Hint, goal: &str, hits: &mut Vec<ScoredHit>) -> String {
    if hint.label == "Picture and video"
        && (goal_has(goal, &["convert", "format", "mp4", "mov"]))
        && goal_has(goal, &["video", "footage", "film"])
    {
        let mut converters = Vec::new();
        for (index, text) in focus.iter().enumerate() {
            if contains_phrase(text, "video conversion") || contains_phrase(text, "transcoding") {
                converters.push(ScoredHit {
                    index,
                    score: 20,
                    rank: 0,
                });
            }
        }
        if !converters.is_empty() {
            *hits = converters;
            return hint.label.to_string();
        }
    }
    if hint.label == "Picture and video"
        && goal_has(goal, &["video", "footage", "film"])
        && !goal_has(goal, &["photo", "picture"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            contains_phrase(text, "video")
                && !contains_phrase(text, "image editor")
                && !contains_phrase(text, "photo editing")
        });
        if hits.is_empty() {
            return "Video editing".to_string();
        }
    }
    if hint.label == "Picture and video"
        && goal_has(goal, &["photo", "picture"])
        && !goal_has(goal, &["video", "face", "3d", "deepfake"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            !contains_phrase(text, "face swap")
                && !contains_phrase(text, "deepfake")
                && !contains_phrase(text, "face manipulation")
                && (word_in_focus(text, "photo")
                    || contains_phrase(text, "image edit")
                    || contains_phrase(text, "image editor")
                    || contains_phrase(text, "photo editor"))
        });
        if hits.is_empty() {
            return "Photo editing".to_string();
        }
    }
    if hint.label == "MCP server"
        && goal_has(goal, &["build", "create", "develop", "write", "scaffold"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            contains_phrase(text, "mcp sdk")
                || contains_phrase(text, "mcp framework")
                || contains_phrase(text, "mcp server framework")
                || contains_phrase(text, "build mcp")
                || contains_phrase(text, "building an mcp")
        });
        if hits.is_empty() {
            return "MCP server framework".to_string();
        }
    }
    hint.label.to_string()
}

/// Break any goal into roles. Specific parts of the job (a website's backend,
/// a game's physics) are filled first, from tools whose own text says they do
/// that part. A category search is used only when no part of the job matched.
/// The part of a goal that says what the thing must do. "A website that
/// removes the background from photos" gives "removes the background from
/// photos".
fn job_clause(goal: &str) -> Option<String> {
    let goal = normalize_goal(goal);
    for marker in [" that ", " which "] {
        if let Some(at) = goal.find(marker) {
            let clause = goal[at + marker.len()..].trim();
            if clause.split_whitespace().count() >= 2 {
                return Some(clause.to_string());
            }
        }
    }
    None
}

/// Plan a job. A wrapper such as a website or an app is planned from its own
/// parts (design, hosting, backend). The job it exists to do needs a tool of
/// its own, so that clause is planned too and its pick goes first.
pub fn plan_stack(tools: &[Tool], goal: &str, constraints: Option<&str>) -> StackPlan {
    let mut plan = plan_whole(tools, goal, constraints);
    if let Some(clause) = job_clause(goal) {
        let job = plan_whole(tools, &clause, constraints);
        if let Some(role) = job.roles.into_iter().next() {
            let known = plan.roles.iter().any(|have| {
                have.pick == role.pick
                    || have.role == role.role
                    || have.backup.as_deref() == Some(role.pick.as_str())
            });
            if !known && plan.roles.len() < 6 {
                plan.build_order.insert(0, role.role.clone());
                plan.roles.insert(0, role);
            }
        }
    }
    plan
}

fn plan_whole(tools: &[Tool], goal: &str, constraints: Option<&str>) -> StackPlan {
    let mut query = goal.trim().to_string();
    if let Some(extra) = constraints.map(str::trim).filter(|text| !text.is_empty()) {
        query.push(' ');
        query.push_str(extra);
    }
    let goal_l = normalize_goal(&query);
    let words = distinctive_words(&goal_l);
    let securityish = goal_has(
        &goal_l,
        &[
            "red team",
            "pentest",
            "pen test",
            "security",
            "audit",
            "vuln",
            "vulnerability",
            "vulnerabilities",
            "security hole",
        ],
    );
    let ranked = fused_ranked(tools, &query);
    let best_score = ranked.first().map(|row| row.score).unwrap_or(0.0);
    let focus: Vec<String> = tools.iter().map(focus_blob).collect();
    let body: Vec<String> = tools.iter().map(haystack).collect();

    let mut roles: Vec<StackRole> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    let mut hinted = false;
    for hint in HINTS {
        if !hint_triggered(hint, &goal_l) {
            continue;
        }
        hinted = true;
        let mut hits = rank_hint(tools, &focus, &body, hint, &goal_l, securityish);
        if hits.iter().any(|hit| !set_aside(&tools[hit.index])) {
            hits.retain(|hit| !set_aside(&tools[hit.index]));
        }
        hits = prefer_subject(tools, &focus, hits, hint, &goal_l);
        let gap_label = refine_hits(&focus, hint, &goal_l, &mut hits);
        let nouns = outcome_nouns(&goal_l);
        for hit in hits.iter_mut() {
            let text = &focus[hit.index];
            for word in &nouns {
                if word_in_focus(text, word) {
                    hit.score += 2;
                }
            }
            if goal_has(&goal_l, &["convert", "format", "mp4", "mov"])
                && (contains_phrase(text, "video conversion")
                    || contains_phrase(text, "transcoding"))
            {
                hit.score += 8;
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then(a.rank.cmp(&b.rank))
                .then(a.index.cmp(&b.index))
        });
        let Some(top) = hits.first() else {
            let satisfied = roles.iter().any(|role| {
                tools.iter().enumerate().any(|(index, tool)| {
                    tool.name == role.pick
                        && hint_score(&focus[index], &body[index], hint, &goal_l) > 0
                })
            });
            if !satisfied && !gaps.iter().any(|gap| gap == &gap_label) {
                gaps.push(gap_label);
            }
            continue;
        };
        if roles.len() >= 6 {
            continue;
        }
        let pick_focus = focus_hits_for_hint(&focus[top.index], hint);
        let backup = hits.iter().skip(1).find(|hit| {
            if tools[hit.index].name == tools[top.index].name {
                return false;
            }
            let hits_on_role = focus_hits_for_hint(&focus[hit.index], hint);
            if hint.accept.is_empty() {
                hits_on_role > 0 && (pick_focus < 2 || hits_on_role >= pick_focus)
            } else {
                hits_on_role > 0 && hits_on_role * 2 >= pick_focus
            }
        });
        let subjects = subject_words(&goal_l);
        let subject_hits = subjects
            .iter()
            .filter(|word| word_in_focus(&focus[top.index], word))
            .count();
        let role_confidence = if !subjects.is_empty() && subject_hits > 0 {
            (subject_hits as f32 / subjects.len() as f32)
                .max(0.6)
                .min(1.0)
        } else if hint.accept.is_empty() {
            let denom = strong_words(&distinctive_words(hint.search)).len().max(1) as f32;
            (pick_focus as f32 / denom).clamp(0.0, 1.0)
        } else {
            (pick_focus as f32 / 2.0).clamp(0.0, 1.0)
        };
        let role_label = if hint.label == "Database"
            && contains_phrase(&focus[top.index], "context database")
            && !contains_phrase(&focus[top.index], "postgres")
        {
            "Agent context database"
        } else {
            hint.label
        };
        push_role(
            &mut roles,
            role_label,
            &tools[top.index],
            backup.map(|hit| tools[hit.index].name.clone()),
            role_confidence,
        );
    }

    if !roles.is_empty() {
        let build_order = roles.iter().map(|role| role.role.clone()).collect();
        let scope_note = if securityish {
            "Test only apps and targets you own or are authorized to test. Do not point these tools at anyone else's system."
        } else {
            "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job."
        };
        let suggested = suggested_additions(tools, securityish);
        return StackPlan {
            goal: goal.trim().to_string(),
            scope_note: scope_note.to_string(),
            roles,
            gaps,
            suggested_additions: suggested,
            build_order,
        };
    }

    if hinted {
        let build_order = roles.iter().map(|role| role.role.clone()).collect();
        return StackPlan {
            goal: goal.trim().to_string(),
            scope_note: "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job.".into(),
            roles,
            gaps,
            suggested_additions: suggested_additions(tools, securityish),
            build_order,
        };
    }

    let nouns = outcome_nouns(&goal_l);
    let building = wants_a_builder(&goal_l);
    let label = outcome_label(&goal_l);
    let mut chosen: Option<(i32, usize)> = None;
    for row in &ranked {
        let tool = &tools[row.index];
        if !usable(tool) || set_aside(tool) {
            continue;
        }
        if security_topic(tool)
            && !securityish
            && !goal_has(
                &goal_l,
                &["password", "credential", "vault", "spyware", "stalker"],
            )
        {
            continue;
        }
        let focus = deliver_blob(tool);
        if building && !is_builder(tool, &focus) {
            continue;
        }
        let specific: Vec<&String> = nouns.iter().filter(|word| word.len() >= 6).collect();
        let needed: Vec<&String> = if specific.is_empty() {
            nouns.iter().collect()
        } else {
            specific
        };
        let hits = if nouns.is_empty() {
            if word_hits(tool, &words) == 0 {
                continue;
            }
            1
        } else {
            if needed.iter().any(|word| !outcome_hit(&focus, word)) {
                continue;
            }
            let count = nouns
                .iter()
                .filter(|word| outcome_hit(&focus, word))
                .count() as i32;
            if count == 0 {
                continue;
            }
            count
        };
        if chosen.map(|(best, _)| hits > best).unwrap_or(true) {
            chosen = Some((hits, row.index));
        }
    }
    if let Some((_, index)) = chosen {
        push_role(
            &mut roles,
            &label,
            &tools[index],
            None,
            confidence(
                ranked
                    .iter()
                    .find(|row| row.index == index)
                    .map(|row| row.score)
                    .unwrap_or(0.0),
                best_score,
            ),
        );
    } else {
        gaps.push(label);
    }

    let suggested = suggested_additions(tools, securityish);

    let build_order = roles.iter().map(|role| role.role.clone()).collect();
    let scope_note = if securityish {
        "Test only apps and targets you own or are authorized to test. Do not point these tools at anyone else's system."
    } else {
        "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job."
    };

    StackPlan {
        goal: goal.trim().to_string(),
        scope_note: scope_note.to_string(),
        roles,
        gaps,
        suggested_additions: suggested,
        build_order,
    }
}

/// How far down the meaning search a tool can sit and still pass the
/// relevance check with only one shared word.
const AGREE: usize = 5;
/// How far down the meaning search a plan pick can sit and still move up.
const PLAN_AGREE: usize = 8;
/// Words that make a query a security job.
const SECURITY_WORDS: &[&str] = &[
    "red team",
    "pentest",
    "pen test",
    "security",
    "audit",
    "vuln",
    "vulnerability",
    "vulnerabilities",
    "exploit",
    "hack",
    "hacking",
    "leak",
    "leaked",
    "secret",
    "secrets",
    "password",
    "passwords",
    "credential",
    "credentials",
    "port",
    "ports",
    "intercept",
    "traffic",
    "reverse engineer",
    "binary",
    "phishing",
    "malware",
    "osint",
    "wifi",
];

/// Order for a one-tool search. The meaning search's first choice stays
/// first. Plan picks the search also ranks near the top come right after it,
/// so a whole job ("3D racing game") still shows the parts it needs, then the
/// rest of the meaning search. A single name, such as "Blender", stays a
/// name search.
pub fn route_order(tools: &[Tool], query: &str) -> Vec<usize> {
    let ranked = fused_ranked(tools, query);
    let mut order: Vec<usize> = ranked.iter().map(|row| row.index).collect();
    let needle = query.trim();
    if tools
        .iter()
        .any(|tool| tool.name.eq_ignore_ascii_case(needle))
    {
        return order;
    }
    let mut plan_picks: Vec<usize> = Vec::new();
    let plan = plan_stack(tools, query, None);
    if !plan.roles.is_empty() {
        // A job with several parts ("3D racing game") shows each part. For a
        // single need, a plan pick moves up only when the search agrees it
        // fits: a word like "video" or "agent" can fire a role whose pick
        // does a different job.
        let whole_job = plan.roles.len() >= 2;
        let lead_gone = order.first().is_some_and(|index| {
            tools[*index]
                .note
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .contains("deleted")
        });
        let lead_blocked = order
            .first()
            .is_some_and(|index| hint_rejects(&tools[*index], query));
        let mut front: Vec<(i32, usize)> = Vec::new();
        for role in &plan.roles {
            if let Some(index) = tools.iter().position(|tool| tool.name == role.pick) {
                if front.iter().any(|(_, seen)| *seen == index) {
                    continue;
                }
                // A deleted repo or a tool the planner rejected is not a
                // result, so the plan pick can lead even from further down.
                if !whole_job
                    && !lead_gone
                    && !hint_accepts(&tools[index], query)
                    && !order.iter().take(PLAN_AGREE).any(|seen| *seen == index)
                {
                    continue;
                }
                front.push((query_fit(&focus_blob(&tools[index]), query), index));
            }
        }
        front.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        // The search's first choice stays first unless a plan pick matches
        // the query's own words better. A security tool does not hold the
        // lead on a job that is not about security, the same rule the
        // planner uses.
        let security_job = goal_has(&normalize_goal(query), SECURITY_WORDS);
        let lead_fit = order
            .first()
            .map(|index| {
                if security_topic(&tools[*index]) && !security_job {
                    -1
                } else {
                    query_fit(&focus_blob(&tools[*index]), query)
                }
            })
            .unwrap_or(0);
        // A plan pick leads when it matches more of the query than the search
        // leader, or the same amount when it is the tool the hint asked for
        // and the leader is not. "put 3d on a website" stays three.js, which
        // matches "3d" and "website" better than the website plan's Figma.
        let plan_fit = front.first().map(|(fit, _)| *fit).unwrap_or(-1);
        let plan_index = front.first().map(|(_, index)| *index);
        let lead_accepts = order
            .first()
            .is_some_and(|index| hint_accepts(&tools[*index], query));
        let plan_accepts = plan_index.is_some_and(|index| hint_accepts(&tools[index], query));
        let plan_converts = plan_index.is_some_and(|index| {
            let focus = focus_blob(&tools[index]);
            contains_phrase(&focus, "video conversion") || contains_phrase(&focus, "transcoding")
        });
        let query_converts = goal_has(&normalize_goal(query), &["convert", "mp4", "mov"]);
        // A rejected search leader only steps aside when the plan pick matches
        // the query at least as well. Otherwise a video hint's "face swap"
        // rejection would replace FaceFusion with Blender.
        // A leader the hint accepts still steps aside for an accepted plan
        // pick when the hint rejects the leader for something the job never
        // asked for and the pick is not rejected itself.
        let plan_clean = plan_accepts
            && plan_index.is_some_and(|index| !hint_rejects_unasked(&tools[index], query));
        let lead_unasked = order
            .first()
            .is_some_and(|index| hint_rejects_unasked(&tools[*index], query));
        // A retired or dormant leader steps aside for a maintained plan pick
        // that does the same job, the way the planner sets it aside.
        let lead_retired = order.first().is_some_and(|index| set_aside(&tools[*index]))
            && plan_accepts
            && plan_index.is_some_and(|index| !set_aside(&tools[index]));
        let lead_rejected = lead_gone
            || lead_retired
            || (lead_blocked && !lead_accepts && (plan_fit >= lead_fit || plan_accepts))
            || (lead_unasked && plan_clean);
        let beats_lead = lead_rejected
            || plan_fit > lead_fit
            || (plan_fit == lead_fit && plan_accepts && !lead_accepts)
            || (plan_converts && query_converts);
        plan_picks = front.into_iter().map(|(_, index)| index).collect();
        let lead = if beats_lead {
            None
        } else {
            order.first().copied()
        };
        order.retain(|index| !plan_picks.contains(index) && Some(*index) != lead);
        let mut merged: Vec<usize> = lead.into_iter().collect();
        merged.extend(plan_picks.iter().filter(|index| Some(**index) != lead));
        merged.append(&mut order);
        order = merged;
    }
    if asks_for_database(query) {
        order.retain(|index| is_app_database(&tools[*index], query));
        return order;
    }
    if asks_for_local_model(query) {
        order.retain(|index| runs_local_model(&tools[*index]));
        return order;
    }
    keep_relevant(tools, query, order, &plan_picks)
}

fn stores_app_data(goal: &str) -> bool {
    goal_has(
        goal,
        &["app data", "to my app", "my app", "application data"],
    ) || (goal.contains("store") && goal.contains("data") && goal.contains("database"))
}

pub fn asks_for_local_model(query: &str) -> bool {
    let goal = normalize_goal(query);
    goal_has(
        &goal,
        &["local llm", "local model", "local ai", "run a local"],
    )
}

/// A tool that downloads or serves a language model on the user's machine.
/// A coding agent or a search app that can call Ollama is not that tool.
fn runs_local_model(tool: &Tool) -> bool {
    let name = tool.name.to_lowercase();
    if name == "open interpreter" {
        return true;
    }
    let focus = focus_blob(tool);
    if [
        "pair programming",
        "answering engine",
        "meeting note",
        "voice cloning",
        "3d architecture",
        "diffusion model",
        "coding-agent",
        "coding agent",
        "mining card",
        "gpu unlock",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
    {
        return false;
    }
    [
        "run llm locally",
        "llm inference",
        "inference engine",
        "model runner",
        "llama.cpp",
        "running open models",
        "running llms",
        "local model webui",
        "ollama frontend",
        "local ai studio",
        "local llm desktop",
        "lm studio",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
}

pub fn asks_for_database(query: &str) -> bool {
    let goal = normalize_goal(query);
    goal_has(&goal, &["database", "postgres", "sqlite", "mysql"])
}

/// A tool you add to an app as its database. A list that mentions the word,
/// or a scanner that attacks one, is not a database.
fn is_app_database(tool: &Tool, query: &str) -> bool {
    let focus = focus_blob(tool);
    let reject = [
        "sql injection",
        "database takeover",
        "curated lists",
        "learn by building",
        "interview prep",
        "code review",
    ];
    if reject.iter().any(|phrase| contains_phrase(&focus, phrase)) {
        return false;
    }
    let goal = normalize_goal(query);
    if goal_has(&goal, &["postgres"]) {
        return contains_phrase(&focus, "postgres");
    }
    if goal_has(&goal, &["sqlite"]) {
        return contains_phrase(&focus, "sqlite") && contains_phrase(&focus, "database");
    }
    if goal_has(&goal, &["mysql"]) {
        return contains_phrase(&focus, "mysql");
    }
    [
        "postgres",
        "backend as a service",
        "vector database",
        "embedding database",
        "relational database",
        "context database",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
        && !(stores_app_data(&goal)
            && contains_phrase(&focus, "context database")
            && !contains_phrase(&focus, "postgres")
            && !contains_phrase(&focus, "backend as a service"))
}

/// Plan picks stay. Everything else has to share a real query word.
/// When nothing on the list shares a word, the meaning order is kept.
fn keep_relevant(
    tools: &[Tool],
    query: &str,
    order: Vec<usize>,
    plan_picks: &[usize],
) -> Vec<usize> {
    let any_mention = tools.iter().any(|tool| mentions_query(tool, query));
    if !any_mention {
        return order;
    }
    // Keep the order route_order already set; only drop what does not fit.
    let mut kept = Vec::new();
    for index in &order {
        if kept.contains(index) {
            continue;
        }
        if plan_picks.contains(index) || mentions_query(&tools[*index], query) {
            kept.push(*index);
        }
    }
    if kept.is_empty() {
        order
    } else {
        kept
    }
}

fn query_fit(focus: &str, query: &str) -> i32 {
    distinctive_words(&normalize_goal(query))
        .into_iter()
        .filter(|word| word_in_focus(focus, word) || crate::meaning::shares_root(focus, word))
        .map(|word| {
            let mut score = if word.len() >= 6 { 3 } else { 1 };
            if !matches!(
                word.as_str(),
                "website" | "app" | "application" | "video" | "tool" | "tools"
            ) {
                score += 6;
            }
            score
        })
        .sum()
}

/// A pick stays when it shares every real query word. A plan role stays when
/// it shares at least one, so "turn a photo into a 3D model" still finds the
/// image-to-3D tool even though the verb "turn" is not in its text. A plan
/// role that shares none of the words is dropped, and so is every other tool.
/// When nothing qualifies, the list is empty.
/// `relevant_order` for a cost filter. Relevance is judged against the whole
/// shelf first, then the filter drops what does not match. Ranking only the
/// filtered tools would make the closest leftover look like a fit.
pub fn relevant_order_for_cost(tools: &[Tool], query: &str, cost: &str) -> Vec<usize> {
    let order = relevant_order(tools, query);
    if !crate::cost_filter_active(cost) {
        return order;
    }
    order
        .into_iter()
        .filter(|index| crate::cost_match(&tools[*index], cost))
        .collect()
}

pub fn relevant_order(tools: &[Tool], query: &str) -> Vec<usize> {
    // A pick is something to use. A deleted repo stays findable by search
    // and by name, with its note, but it is never a pick or an alternative.
    let order: Vec<usize> = route_order(tools, query)
        .into_iter()
        .filter(|index| usable(&tools[*index]))
        .collect();
    let top: Vec<usize> = fused_ranked(tools, query)
        .iter()
        .take(AGREE)
        .map(|row| row.index)
        .collect();
    let plan = plan_stack(tools, query, None);
    let mut role_names: Vec<String> = Vec::new();
    for role in &plan.roles {
        if !role_names.iter().any(|name| name == &role.pick) {
            role_names.push(role.pick.clone());
        }
        if let Some(backup) = &role.backup {
            if !role_names.iter().any(|name| name == backup) {
                role_names.push(backup.clone());
            }
        }
    }
    let matched: Vec<usize> = order
        .into_iter()
        .filter(|index| {
            let tool = &tools[*index];
            if fits_query(tool, query) {
                return true;
            }
            // Plain wording rarely repeats every word of a tool's text. A
            // tool the meaning search ranks near the top stays when it shares
            // at least one real word with the query.
            if top.contains(index) && shares_any_term(tool, query) && !does_other_job(tool, query) {
                return true;
            }
            role_names.iter().any(|name| name == &tool.name) && shares_any_term(tool, query)
        })
        .collect();
    if !matched.is_empty() || plan.roles.is_empty() {
        return matched;
    }
    // The job matcher already chose a tool. Keep that pick when the wording
    // does not share a word with the tool's own text.
    let mut picks = Vec::new();
    for role in &plan.roles {
        if let Some(index) = tools.iter().position(|tool| tool.name == role.pick) {
            if !picks.contains(&index) {
                picks.push(index);
            }
        }
    }
    picks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled_tools;

    fn picks(goal: &str) -> Vec<String> {
        plan_stack(&bundled_tools(), goal, None)
            .roles
            .into_iter()
            .map(|role| role.pick)
            .collect()
    }

    #[test]
    fn a_tool_the_person_added_themselves_is_described_as_not_checked() {
        let mut tools = bundled_tools();
        let mut own = tools[0].clone();
        assert!(!how_to_use(&own).contains("not been checked"));
        own.unchecked = true;
        assert!(how_to_use(&own).contains("not been checked"), "{}", how_to_use(&own));
        tools.push(own);
    }

    #[test]
    fn a_website_that_does_a_job_also_gets_the_tool_for_that_job() {
        let got = picks("build a website that removes the background from product photos");
        assert!(got.iter().any(|pick| pick == "rembg"), "{got:?}");
        assert!(got.iter().any(|pick| pick == "Supabase"), "{got:?}");
        assert!(got.len() >= 3, "the website roles stay: {got:?}");
    }

    #[test]
    fn a_clause_the_plan_already_covers_adds_no_second_pick() {
        let got = picks("build a web scraper that saves to a database");
        assert_eq!(got, ["Crawl4AI", "Supabase"]);
    }

    fn assert_real(plan: &StackPlan) {
        let tools = bundled_tools();
        assert!(
            !plan.roles.is_empty() || !plan.gaps.is_empty(),
            "{}",
            plan.goal
        );
        for role in &plan.roles {
            assert!(
                tools.iter().any(|tool| tool.name == role.pick),
                "invented pick {}",
                role.pick
            );
            if let Some(backup) = &role.backup {
                assert!(
                    tools.iter().any(|tool| tool.name == *backup),
                    "invented backup {backup}"
                );
            }
        }
        println!(
            "PLAN {}\n  picks: {}\n  gaps: {}\n  add: {}",
            plan.goal,
            plan.roles
                .iter()
                .map(|role| {
                    match &role.backup {
                        Some(backup) => format!("{}={} ({})", role.role, role.pick, backup),
                        None => format!("{}={}", role.role, role.pick),
                    }
                })
                .collect::<Vec<_>>()
                .join(" | "),
            if plan.gaps.is_empty() {
                "none".into()
            } else {
                plan.gaps.join(", ")
            },
            if plan.suggested_additions.is_empty() {
                "none".into()
            } else {
                plan.suggested_additions.join(", ")
            }
        );
    }

    #[test]
    fn plans_for_many_goals() {
        let tools = bundled_tools();
        let goals = [
            "build a website",
            "make a desktop app",
            "a tool-calling agent",
            "a Claude skill",
            "red team my web app",
            "build a trading bot",
            "a web scraper and data pipeline",
            "automate video and photo editing",
            "turn a 3D character into a game sprite",
            "a desktop pet for Windows",
            "build an MCP server",
            "a local AI chat setup",
            "a social media content workflow",
            "deploy an app",
            "organize a neighborhood astronomy night",
        ];
        for goal in goals {
            let plan = plan_stack(&tools, goal, None);
            assert_real(&plan);
        }
        let site = plan_stack(&tools, "build a website", None);
        let names: Vec<_> = site.roles.iter().map(|role| role.pick.as_str()).collect();
        assert!(
            names
                .iter()
                .any(|name| *name == "Figma" || *name == "Supabase" || *name == "Coolify"),
            "{names:?}"
        );
        let red = plan_stack(&tools, "red team my web app", None);
        assert!(red.scope_note.contains("authorized"));
        assert!(red.roles.iter().any(|role| {
            let tools = bundled_tools();
            tools.iter().any(|tool| {
                tool.name == role.pick
                    && (tool
                        .topics
                        .iter()
                        .any(|topic| topic == "safety" || topic == "testing"))
            })
        }));
        assert!(red.suggested_additions.iter().any(|name| name == "Semgrep"));
        assert!(!red
            .suggested_additions
            .iter()
            .any(|name| name.eq_ignore_ascii_case("nuclei")));
    }

    fn names_of(plan: &StackPlan) -> Vec<String> {
        let mut names = Vec::new();
        for role in &plan.roles {
            names.push(role.pick.clone());
            if let Some(backup) = &role.backup {
                names.push(backup.clone());
            }
        }
        names
    }

    #[test]
    fn job_fit_follows_the_outcome() {
        let tools = bundled_tools();

        let site = plan_stack(&tools, "build a website with 3D", None);
        assert_real(&site);
        let site_names = names_of(&site);
        assert!(
            site.roles.iter().any(|role| role.role.contains("Website")
                || role.pick == "Lovable"
                || role.pick == "Figma"
                || role.pick == "Supabase"
                || role.pick == "Coolify"),
            "{site:?}"
        );
        assert!(
            !site_names.iter().any(|name| name == "Bitwarden"),
            "password vault is not a website backend: {site_names:?}"
        );
        assert!(site.roles.len() >= 2, "{site:?}");
        let assets = site.roles.iter().find(|role| role.role == "3D assets");
        if let Some(role) = assets {
            assert_ne!(role.pick, "Bitwarden");
        }
        assert!(
            site_names
                .iter()
                .any(|name| name == "Figma" || name == "Lovable"),
            "{site_names:?}"
        );
        assert!(
            site_names.iter().any(|name| name == "Coolify"),
            "{site_names:?}"
        );
        assert!(
            site_names.iter().any(|name| name == "Supabase"),
            "{site_names:?}"
        );
        assert!(
            site.roles
                .iter()
                .any(|role| role.role == "3D on the web" && role.pick == "three.js"),
            "{site_names:?} gaps={:?}",
            site.gaps
        );
        assert!(
            !site.gaps.iter().any(|gap| gap == "3D on the web"),
            "{:?}",
            site.gaps
        );
        for name in [
            "Maxun",
            "Apify",
            "Craft Anything",
            "Google Stitch",
            "lemo-opuscar",
        ] {
            assert!(
                !site_names.iter().any(|got| got == name),
                "{name} is not part of building a website: {site_names:?}"
            );
        }
        let hosting = site
            .roles
            .iter()
            .find(|role| role.role == "Website hosting");
        assert!(hosting.is_some_and(|role| role.backup.as_deref() != Some("AppFlowy")));
        let backend = site
            .roles
            .iter()
            .find(|role| role.role == "Website backend");
        assert!(backend.is_some_and(|role| role.backup.as_deref() != Some("Pinecone")));
        assert!(
            site.roles
                .iter()
                .any(|role| role.role == "3D assets" && role.pick == "TRELLIS.2"),
            "{site_names:?}"
        );

        let game = plan_stack(&tools, "3D racing game for Windows", None);
        assert_real(&game);
        let game_names = names_of(&game);
        assert!(
            game.roles
                .iter()
                .any(|role| role.role == "Game physics" && role.pick == "Jolt Physics"),
            "{game_names:?}"
        );
        assert!(
            game.roles.iter().any(|role| {
                role.role == "Game engine" && (role.pick == "Godot" || role.pick == "Unreal MCP")
            }),
            "{game_names:?}"
        );
        assert!(
            game_names.iter().any(|name| name == "Godot"),
            "{game_names:?}"
        );
        assert!(
            !game_names
                .iter()
                .any(|name| name == "Locally Uncensored" || name == "lemo-opuscar"),
            "film styles and a local image studio are not the racing game: {game_names:?}"
        );
        let route = route_order(&tools, "3D racing game for Windows");
        let top: Vec<_> = route
            .iter()
            .take(4)
            .map(|index| tools[*index].name.as_str())
            .collect();
        assert!(top.contains(&"Jolt Physics"), "{top:?}");
        assert!(
            top.iter()
                .any(|name| *name == "Godot" || *name == "Unreal MCP"),
            "{top:?}"
        );
        let exact = route_order(&tools, "Blender");
        assert_eq!(tools[exact[0]].name, "Blender");

        let red = plan_stack(&tools, "red-team an app for security holes", None);
        assert_real(&red);
        let red_names = names_of(&red);
        assert!(
            !red_names.iter().any(|name| name == "Zero Breach Toolkit"),
            "a spyware check is not an app test: {red_names:?}"
        );
        assert!(
            red_names
                .iter()
                .any(|name| name == "Nuclei" || name == "Strix" || name == "Nmap"),
            "app testing needs a scanner: {red_names:?}"
        );
        assert!(red.scope_note.contains("authorized"));

        let phone = plan_stack(&tools, "check my phone for spyware", None);
        assert_real(&phone);
        let phone_names = names_of(&phone);
        assert!(
            phone_names.iter().any(|name| name == "Zero Breach Toolkit"),
            "a spyware check should still find the spyware tool: {phone_names:?}"
        );

        let vault = plan_stack(&tools, "password manager for my team", None);
        assert_real(&vault);
        assert!(
            names_of(&vault).iter().any(|name| name == "Bitwarden"),
            "{:?}",
            names_of(&vault)
        );

        let voice = plan_stack(&tools, "make a voice clone", None);
        assert_real(&voice);
        assert!(
            voice.roles.iter().any(|role| {
                tools.iter().any(|tool| {
                    tool.name == role.pick && tool.topics.iter().any(|topic| topic == "voice")
                })
            }),
            "{:?}",
            names_of(&voice)
        );

        let desktop = plan_stack(
            &tools,
            "desktop app for Windows that opens by double-click",
            None,
        );
        assert_real(&desktop);
        let desktop_names = names_of(&desktop);
        assert!(
            desktop
                .roles
                .iter()
                .any(|role| role.role == "Desktop app" && role.pick == "Tauri"),
            "{desktop_names:?}"
        );
        assert!(
            !desktop_names
                .iter()
                .any(|name| name == "Locally Uncensored" || name == "Strata"),
            "{desktop_names:?}"
        );
        let windows_app = plan_stack(&tools, "Windows desktop app", None);
        assert!(
            windows_app.roles.iter().any(|role| role.pick == "Tauri"),
            "{:?}",
            names_of(&windows_app)
        );

        let instagram = plan_stack(&tools, "scrape Instagram posts", None);
        assert_real(&instagram);
        let instagram_names = names_of(&instagram);
        assert!(
            instagram
                .roles
                .iter()
                .any(|role| role.pick == "instagrapi" && role.confidence >= 0.6),
            "{instagram_names:?} {:?}",
            instagram
                .roles
                .iter()
                .map(|role| (role.pick.as_str(), role.confidence))
                .collect::<Vec<_>>()
        );
        assert!(
            !instagram_names
                .iter()
                .any(|name| { name == "Postiz" || name == "Sherlock" || name == "Crawl4AI" }),
            "{instagram_names:?}"
        );

        let promo = plan_stack(
            &tools,
            "make a short marketing video for a local business",
            None,
        );
        assert_real(&promo);
        let promo_names = names_of(&promo);
        assert!(
            promo.roles.iter().any(|role| {
                role.role == "Marketing video"
                    && (role.pick == "Remotion"
                        || role.pick == "Viewmax"
                        || role.pick == "ComfyUI"
                        || role.pick == "Raea (Render Anything Engine)")
            }),
            "{promo_names:?}"
        );
        assert!(
            !promo_names
                .iter()
                .any(|name| name == "AutoClip_mvp" || name == "Blender"),
            "{promo_names:?}"
        );

        let library = route_order(&tools, "web 3D library for a website");
        assert_eq!(
            tools[library[0]].name, "three.js",
            "{:?}",
            tools[library[0]].name
        );

        let red_app = plan_stack(&tools, "red-team an app for security holes", None);
        let red_names = names_of(&red_app);
        assert!(
            red_names.iter().any(|name| name == "TruffleHog"),
            "{red_names:?} gaps={:?}",
            red_app.gaps
        );
        assert!(
            red_names.iter().any(|name| name == "Strix"),
            "{red_names:?}"
        );
        assert!(
            !red_app
                .gaps
                .iter()
                .any(|gap| gap.to_lowercase().contains("secret")),
            "{:?}",
            red_app.gaps
        );

        let gallery = plan_stack(
            &tools,
            "photo gallery website for a wedding photographer",
            None,
        );
        assert_real(&gallery);
        let gallery_names = names_of(&gallery);
        assert!(
            gallery_names
                .iter()
                .any(|name| name == "Figma" || name == "Coolify" || name == "Supabase"),
            "{gallery_names:?}"
        );
        assert!(
            !gallery_names.iter().any(|name| name == "Blender"),
            "{gallery_names:?}"
        );

        let posting = plan_stack(&tools, "automate posting to social media", None);
        assert_real(&posting);
        assert!(
            posting.roles.iter().any(|role| role.pick == "Postiz"),
            "{:?}",
            names_of(&posting)
        );
        assert!(!names_of(&posting).iter().any(|name| name == "Sherlock"));

        let captions = plan_stack(&tools, "transcribe and caption a video", None);
        assert_real(&captions);
        let caption_names = names_of(&captions);
        assert!(
            caption_names
                .iter()
                .any(|name| name == "Whisper" || name == "VoiceStudio"),
            "{caption_names:?}"
        );
        assert!(
            !caption_names.iter().any(|name| name == "Blender"),
            "{caption_names:?}"
        );

        let mobile = plan_stack(&tools, "build a mobile app", None);
        assert_real(&mobile);
        let mobile_names = names_of(&mobile);
        assert!(
            mobile.roles.iter().any(|role| role.pick == "Tauri"),
            "{mobile_names:?} gaps={:?}",
            mobile.gaps
        );
        assert!(
            !mobile_names
                .iter()
                .any(|name| { name == "AppFlowy" || name == "Supabase" || name == "instagrapi" }),
            "{mobile_names:?}"
        );
        let android = plan_stack(&tools, "create an Android app", None);
        assert!(
            android.roles.iter().any(|role| role.pick == "Tauri"),
            "{:?} gaps={:?}",
            names_of(&android),
            android.gaps
        );

        let photos = plan_stack(&tools, "edit photos in batch", None);
        assert_real(&photos);
        let photo_names = names_of(&photos);
        assert!(
            photos.roles.iter().any(|role| role.pick == "ImageMagick"),
            "{photo_names:?} gaps={:?}",
            photos.gaps
        );
        assert!(
            !photo_names.iter().any(|name| name == "FaceFusion"),
            "{photo_names:?}"
        );
        let retouch = plan_stack(&tools, "retouch a batch of pictures", None);
        assert!(
            retouch.roles.iter().any(|role| role.pick == "ImageMagick"),
            "{:?}",
            names_of(&retouch)
        );

        let mcp = plan_stack(&tools, "build an MCP server", None);
        assert_real(&mcp);
        let mcp_names = names_of(&mcp);
        assert!(
            mcp.roles
                .iter()
                .any(|role| { role.pick == "MCP TypeScript SDK" || role.pick == "MCP Python SDK" }),
            "{mcp_names:?} gaps={:?}",
            mcp.gaps
        );
        assert!(
            !mcp_names
                .iter()
                .any(|name| name == "Claude Code Setup" || name == "Headroom"),
            "{mcp_names:?}"
        );
        assert!(
            !mcp.gaps.iter().any(|gap| gap == "MCP server framework"),
            "{:?}",
            mcp.gaps
        );
        let custom = plan_stack(&tools, "write a custom MCP server in TypeScript", None);
        assert!(
            custom
                .roles
                .iter()
                .any(|role| role.pick == "MCP TypeScript SDK"),
            "{:?}",
            names_of(&custom)
        );

        let bot = plan_stack(&tools, "AI chatbot for a small business website", None);
        assert_real(&bot);
        let bot_names = names_of(&bot);
        assert!(
            bot.roles.iter().any(|role| role.pick == "Dify"),
            "{bot_names:?}"
        );
        assert!(
            bot_names
                .iter()
                .any(|name| name == "Figma" || name == "Coolify" || name == "Supabase"),
            "{bot_names:?}"
        );
        assert!(
            !bot_names.iter().any(|name| name == "Locally Uncensored"),
            "{bot_names:?}"
        );

        let pixels = plan_stack(&tools, "pixel art game", None);
        assert_real(&pixels);
        let pixel_names = names_of(&pixels);
        assert!(
            pixels.roles.iter().any(|role| role.pick == "Godot"),
            "{pixel_names:?}"
        );
        assert!(
            !pixel_names.iter().any(|name| name == "Jolt Physics"),
            "{pixel_names:?}"
        );
        let platformer = plan_stack(&tools, "2D platformer for Windows", None);
        assert!(
            platformer.roles.iter().any(|role| role.pick == "Godot"),
            "{:?}",
            names_of(&platformer)
        );
        assert!(
            !names_of(&platformer)
                .iter()
                .any(|name| name == "Jolt Physics"),
            "{:?}",
            names_of(&platformer)
        );

        let landing = plan_stack(&tools, "make a landing page", None);
        assert_real(&landing);
        let landing_names = names_of(&landing);
        assert!(
            landing.roles.iter().any(|role| {
                role.role == "Website design"
                    && (role.pick == "Hallmark"
                        || role.pick == "Figma"
                        || role.pick == "taste-skill"
                        || role.pick == "21st.dev")
            }),
            "{landing_names:?}"
        );
        assert!(
            landing_names.iter().any(|name| name == "Coolify"),
            "{landing_names:?}"
        );
        assert!(
            !landing_names.iter().any(|name| name == "Gophish"),
            "{landing_names:?}"
        );

        for name in [
            "Antigravity",
            "Cursor",
            "Keepa MCP",
            "LM Studio",
            "OpenRouter",
            "Pinecone",
            "Burp Suite",
            "Kali Linux",
            "Zapier",
            "Figma",
            "Google Stitch",
            "InstaPic: Ultrareal",
            "UltraInsta (CuteCaption)",
        ] {
            let tool = tools.iter().find(|tool| tool.name == name).unwrap();
            assert!(tool.link.starts_with("https://"), "{name} has no docs link");
        }
        let deleted = tools
            .iter()
            .find(|tool| tool.name == "instagram-scraper")
            .unwrap();
        assert!(deleted.link.is_empty());
        assert!(deleted.note.as_deref().unwrap_or("").contains("deleted"));
    }

    #[test]
    fn broader_job_sweep() {
        let tools = bundled_tools();
        let goals = [
            "build a website with 3D",
            "3D racing game for Windows",
            "desktop app for Windows that opens by double-click",
            "build a mobile app",
            "scrape Instagram posts",
            "make a short marketing video for a local business",
            "web 3D library for a website",
            "red-team an app for security holes",
            "photo gallery website for a wedding photographer",
            "automate posting to social media",
            "transcribe and caption a video",
            "make a landing page",
            "pixel art game",
            "AI chatbot for a small business website",
            "edit photos in batch",
            "build an MCP server",
            "write a custom MCP server in TypeScript",
            "trade stocks with AI",
            "make a voice clone",
            "password manager for my team",
            "check my phone for spyware",
            "run a local LLM on my computer",
            "design a logo",
            "scrape a website for product prices",
            "host a website I built",
            "write a Claude skill",
            "fuzz a web API I own",
            "convert a folder of pngs to jpg",
            "add a database to my website",
            "summarize a PDF",
        ];
        for goal in goals {
            let plan = plan_stack(&tools, goal, None);
            assert_real(&plan);
            if goal == "convert a folder of pngs to jpg" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "ImageMagick"),
                    "{:?}",
                    names_of(&plan)
                );
            }
            if goal == "scrape a website for product prices" {
                assert!(
                    plan.roles.iter().any(|role| {
                        role.pick == "Crawl4AI"
                            || role.pick == "Scrapling"
                            || role.pick == "Firecrawl"
                    }),
                    "{:?} gaps={:?}",
                    names_of(&plan),
                    plan.gaps
                );
                assert!(
                    !names_of(&plan).iter().any(|name| {
                        name == "Zapier" || name == "Plausible" || name == "AppFlowy"
                    }),
                    "{:?}",
                    names_of(&plan)
                );
            }
            if goal == "host a website I built" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Coolify"),
                    "{:?}",
                    names_of(&plan)
                );
                assert!(
                    !names_of(&plan)
                        .iter()
                        .any(|name| name == "AI Job Search" || name == "Pinecone"),
                    "{:?}",
                    names_of(&plan)
                );
            }
            if goal == "design a logo" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Inkscape"),
                    "{:?} gaps={:?}",
                    names_of(&plan),
                    plan.gaps
                );
            }
            if goal == "summarize a PDF" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Open Notebook"),
                    "{:?} gaps={:?}",
                    names_of(&plan),
                    plan.gaps
                );
            }
            if goal == "add a database to my website" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Supabase"),
                    "{:?}",
                    names_of(&plan)
                );
                assert!(
                    !names_of(&plan)
                        .iter()
                        .any(|name| name == "System Design 101"),
                    "{:?}",
                    names_of(&plan)
                );
            }
            if goal == "run a local LLM on my computer" {
                assert!(
                    names_of(&plan).iter().any(|name| {
                        name == "Ollama"
                            || name == "LM Studio"
                            || name == "llama.cpp"
                            || name == "vLLM"
                    }),
                    "{:?} gaps={:?}",
                    names_of(&plan),
                    plan.gaps
                );
            }
        }
    }

    #[test]
    fn media_and_business_jobs_match_the_outcome() {
        let tools = bundled_tools();
        let cases = [
            (
                "edit a wedding video",
                &["Blender", "FFmpeg", "Remotion"][..],
                &["ImageMagick"][..],
            ),
            (
                "cut together a wedding film",
                &["Blender", "FFmpeg", "Remotion"][..],
                &["ImageMagick"][..],
            ),
            (
                "clone a voice for a video",
                &["VoiceStudio"][..],
                &["ImageMagick"][..],
            ),
            (
                "make a voice clone for a youtube video",
                &["VoiceStudio"][..],
                &["ImageMagick"][..],
            ),
            (
                "remove background from product photos",
                &["rembg"][..],
                &["ImageMagick"][..],
            ),
            (
                "cut out the background of a product shot",
                &["rembg"][..],
                &["ImageMagick"][..],
            ),
            (
                "upscale old photos",
                &["Real-ESRGAN"][..],
                &["ImageMagick", "Fooocus"][..],
            ),
            (
                "enlarge and enhance an old photograph",
                &["Real-ESRGAN"][..],
                &["ImageMagick", "Fooocus"][..],
            ),
            (
                "build a Chrome extension",
                &["WXT"][..],
                &["Craft Anything", "Cline", "harper"][..],
            ),
            (
                "make a browser extension for chrome",
                &["WXT"][..],
                &["Craft Anything", "Cline", "harper"][..],
            ),
            (
                "book clients online",
                &["Cal.com"][..],
                &["Book to Skill"][..],
            ),
            (
                "let customers book a meeting online",
                &["Cal.com"][..],
                &["Book to Skill"][..],
            ),
            (
                "color grade footage",
                &["Blender"][..],
                &["Instagirl WAN 2.2", "ImageMagick"][..],
            ),
            (
                "grade the color of a film",
                &["Blender"][..],
                &["Instagirl WAN 2.2", "ImageMagick"][..],
            ),
            (
                "animate a character",
                &["Blender"][..],
                &["Open LLM VTuber", "Cactus Compute"][..],
            ),
            (
                "bring a character to life with animation",
                &["Blender"][..],
                &["Open LLM VTuber"][..],
            ),
            (
                "make a 3D model from a photo",
                &["TRELLIS.2"][..],
                &["Cactus Compute"][..],
            ),
            (
                "turn a photo into a 3d model",
                &["TRELLIS.2"][..],
                &["Cactus Compute"][..],
            ),
            (
                "create a dashboard for sales data",
                &["Tremor"][..],
                &["OpenTerminal"][..],
            ),
            (
                "sales dashboard with charts",
                &["Tremor"][..],
                &["OpenTerminal"][..],
            ),
            (
                "add payments to a website",
                &["Stripe"][..],
                &["LlamaIndex"][..],
            ),
            ("take credit cards on my site", &["Stripe"][..], &[][..]),
            (
                "track website analytics",
                &["Plausible"][..],
                &["Coolify", "Supabase"][..],
            ),
            (
                "see how many people visit my site",
                &["Plausible"][..],
                &["Coolify"][..],
            ),
            (
                "write blog posts with AI",
                &["Marketing Skills for Claude Code"][..],
                &["Book to Skill"][..],
            ),
            (
                "draft a blog post",
                &["Marketing Skills for Claude Code"][..],
                &["Book to Skill"][..],
            ),
            (
                "build a Discord bot",
                &["discord.js"][..],
                &["Craft Anything"][..],
            ),
            (
                "automate file backups",
                &["restic"][..],
                &["ppt-master", "Presenton"][..],
            ),
            (
                "generate AI images",
                &[
                    "ComfyUI",
                    "Fooocus",
                    "AmateurPhoto",
                    "Open Generative AI",
                    "Open Higgsfield AI",
                ][..],
                &["ImageMagick"][..],
            ),
            (
                "make an AI picture",
                &[
                    "ComfyUI",
                    "Fooocus",
                    "AmateurPhoto",
                    "Open Generative AI",
                    "Open Higgsfield AI",
                ][..],
                &["ImageMagick"][..],
            ),
            (
                "vectorize a logo",
                &["Inkscape"][..],
                &["Pinecone", "Qdrant", "Chroma"][..],
            ),
            (
                "turn a logo into an svg",
                &["Inkscape"][..],
                &["Pinecone"][..],
            ),
            (
                "convert video formats",
                &["FFmpeg"][..],
                &["ImageMagick"][..],
            ),
            (
                "change a video from mov to mp4",
                &["FFmpeg"][..],
                &["ImageMagick"][..],
            ),
            (
                "send email newsletters",
                &["listmonk"][..],
                &["Agentic Inbox"][..],
            ),
            (
                "mail a newsletter to subscribers",
                &["listmonk"][..],
                &["Agentic Inbox"][..],
            ),
            (
                "detect faces in photos",
                &["OpenCV"][..],
                &["ImageMagick", "FaceFusion"][..],
            ),
            (
                "find faces in a picture",
                &["OpenCV"][..],
                &["ImageMagick"][..],
            ),
        ];
        for (goal, want, ban) in cases {
            let plan = plan_stack(&tools, goal, None);
            assert_real(&plan);
            let names = names_of(&plan);
            if want.is_empty() {
                assert!(
                    names.iter().all(|name| !ban.contains(&name.as_str())),
                    "{goal}: {names:?} gaps={:?}",
                    plan.gaps
                );
            } else {
                assert!(
                    plan.roles
                        .iter()
                        .any(|role| want.contains(&role.pick.as_str())),
                    "{goal}: {names:?} gaps={:?}",
                    plan.gaps
                );
                assert!(
                    names.iter().all(|name| !ban.contains(&name.as_str())),
                    "{goal} banned: {names:?}"
                );
            }
        }
        let pay = plan_stack(&tools, "add payments to a website", None);
        assert!(
            pay.roles
                .iter()
                .any(|role| role.role == "Payments" && role.pick == "Stripe"),
            "{:?}",
            pay.roles
        );
        assert!(
            !pay.gaps.iter().any(|gap| gap == "Payments"),
            "{:?}",
            pay.gaps
        );
        let files = plan_stack(&tools, "back up my files", None);
        assert!(
            files.roles.iter().any(|role| role.pick == "restic"),
            "{:?}",
            files.roles
        );
        assert!(
            !files.roles.iter().any(|role| role.pick == "ppt-master"),
            "{:?}",
            files.roles
        );
        let ig = plan_stack(&tools, "scrape Instagram posts", None);
        let ig_role = ig
            .roles
            .iter()
            .find(|role| role.pick == "instagrapi")
            .unwrap();
        assert!(ig_role.confidence >= 0.6, "{}", ig_role.confidence);
    }

    #[test]
    fn twenty_five_more_agent_jobs() {
        let tools = bundled_tools();
        let goals = [
            "trim a long video down to a short clip",
            "add subtitles to a video",
            "record a screencast of my app",
            "generate background music",
            "transcribe a meeting",
            "build a landing page for a bakery",
            "self host my web app",
            "store vectors for a chatbot",
            "draw a flowchart",
            "make an icon set",
            "resize images for the web",
            "convert wav to mp3",
            "watch a page for changes",
            "search the web from an agent",
            "run postgres locally",
            "lint a react project",
            "review a pull request",
            "set up ci for a rust crate",
            "make a slideshow",
            "generate a qr code",
            "ocr a scanned document",
            "translate english to spanish",
            "monitor server logs",
            "build a rest api",
            "deploy a docker container",
            "make a meme",
            "remove silence from a podcast",
        ];
        for goal in goals {
            let plan = plan_stack(&tools, goal, None);
            assert_real(&plan);
            let names = names_of(&plan);
            if goal.contains("video") || goal.contains("clip") {
                assert!(
                    !names.iter().any(|name| name == "ImageMagick"),
                    "{goal}: {names:?}"
                );
            }
            if goal == "store vectors for a chatbot" {
                assert!(
                    plan.roles.iter().any(|role| {
                        role.pick == "Qdrant" || role.pick == "Chroma" || role.pick == "Pinecone"
                    }),
                    "{names:?}"
                );
                assert!(
                    !names
                        .iter()
                        .any(|name| name == "Dify" || name == "LangChain"),
                    "{names:?}"
                );
            }
            if goal == "search the web from an agent" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Firecrawl"),
                    "{names:?}"
                );
                assert!(
                    !names.iter().any(|name| name == "Cactus Compute"),
                    "{names:?}"
                );
            }
            if goal == "generate a qr code" {
                assert!(
                    !names.iter().any(|name| name == "lemo-opuscar"),
                    "{names:?}"
                );
            }
            if goal == "make a slideshow" {
                assert!(
                    names
                        .iter()
                        .any(|name| name == "Presenton" || name == "ppt-master"),
                    "{names:?} gaps={:?}",
                    plan.gaps
                );
            }
            if goal == "draw a flowchart" {
                assert!(
                    plan.roles.iter().any(|role| role.pick == "Diagram Design"),
                    "{names:?} gaps={:?}",
                    plan.gaps
                );
            }
        }
    }

    #[test]
    fn free_filter_keeps_a_real_fit_or_a_gap() {
        let tools = bundled_tools();
        let usable: Vec<_> = tools
            .iter()
            .filter(|tool| crate::cost_match(tool, "free"))
            .cloned()
            .collect();
        for goal in [
            "build a website with 3D",
            "design a landing page",
            "AI chatbot for a small business website",
        ] {
            let plan = plan_stack(&usable, goal, None);
            let names = names_of(&plan);
            assert!(
                !names
                    .iter()
                    .any(|name| name == "AppFlowy" || name == "sqlmap"),
                "{goal}: {names:?} gaps={:?}",
                plan.gaps
            );
        }
        let site = plan_stack(&usable, "build a website with 3D", None);
        let site_names = names_of(&site);
        eprintln!("PLAN website 3D cost=free: {site_names:?}");
        assert!(site_names.iter().any(|name| name == "Coolify"), "{site:?}");
        assert!(site_names.iter().any(|name| name == "Supabase"), "{site:?}");
        let bot = plan_stack(&usable, "AI chatbot for a small business website", None);
        assert!(names_of(&bot).iter().any(|name| name == "Dify"), "{bot:?}");
        let strict: Vec<_> = tools
            .iter()
            .filter(|tool| crate::cost_match(tool, "free_only"))
            .cloned()
            .collect();
        let strict_site = plan_stack(&strict, "build a website with 3D", None);
        let strict_names = names_of(&strict_site);
        assert!(
            !strict_names
                .iter()
                .any(|name| name == "AppFlowy" || name == "sqlmap"),
            "{strict_site:?}"
        );
        let routes = [
            (
                "payment processing",
                Some("Stripe"),
                &["LlamaIndex", "SatDump", "FaceFusion", "ImageMagick"][..],
            ),
            ("back up my files", Some("restic"), &["ppt-master"][..]),
            (
                "detect faces in photos",
                Some("OpenCV"),
                &["ImageMagick", "Figma"][..],
            ),
            ("discord bot", Some("discord.js"), &["Dify"][..]),
        ];
        for (query, want, ban) in routes {
            let order = relevant_order(&tools, query);
            let names: Vec<_> = order
                .iter()
                .take(5)
                .map(|i| tools[*i].name.as_str())
                .collect();
            eprintln!("ROUTE {query}: {names:?}");
            if let Some(want) = want {
                assert!(names.contains(&want), "{query}: {names:?}");
            }
            for banned in ban {
                assert!(
                    !names.contains(banned),
                    "{query} listed {banned}: {names:?}"
                );
            }
        }
        for (query, cost) in [
            ("payment processing", "free"),
            ("accept payments", "free"),
            ("back up my files", "freemium"),
            ("detect faces in photos", "freemium"),
            ("discord bot", "freemium"),
            ("file backup", "freemium"),
        ] {
            let order = relevant_order_for_cost(&tools, query, cost);
            let names: Vec<_> = order.iter().map(|i| tools[*i].name.as_str()).collect();
            eprintln!("ROUTE {query} cost={cost}: {names:?}");
            assert!(names.is_empty(), "{query} cost={cost}: {names:?}");
        }
        let sharper = plan_stack(&tools, "make a low resolution photo sharper", None);
        let sharper_names = names_of(&sharper);
        eprintln!("PLAN sharper: {sharper_names:?}");
        assert_eq!(
            sharper_names.first().map(String::as_str),
            Some("Real-ESRGAN"),
            "{sharper_names:?}"
        );
        for (query, want) in [
            ("build a CRM for a small business", "trycompai/crm"),
            ("automate tasks between apps", "n8n"),
            ("build a website with 3D", "three.js"),
        ] {
            let order = relevant_order(&tools, query);
            let names: Vec<_> = order
                .iter()
                .take(6)
                .map(|i| tools[*i].name.as_str())
                .collect();
            eprintln!("ROUTE job {query}: {names:?}");
            assert!(names.contains(&want), "{query}: {names:?}");
        }
        let strict: Vec<_> = tools
            .iter()
            .filter(|tool| crate::cost_match(tool, "free_only"))
            .cloned()
            .collect();
        for query in ["add a database to my app", "store app data in a database"] {
            let plan = plan_stack(&strict, query, None);
            let names = names_of(&plan);
            eprintln!("PLAN free_only {query}: {names:?} gaps={:?}", plan.gaps);
            assert!(
                !names.iter().any(|name| name == "OpenViking"),
                "{query}: {names:?}"
            );
            assert!(
                plan.gaps.iter().any(|gap| gap == "Database"),
                "{query}: {plan:?}"
            );
        }
        let bare = plan_stack(&strict, "database", None);
        eprintln!(
            "PLAN free_only database: {:?} roles={:?}",
            names_of(&bare),
            bare.roles
                .iter()
                .map(|role| role.role.as_str())
                .collect::<Vec<_>>()
        );
        assert!(names_of(&bare).iter().any(|name| name == "OpenViking"));
        assert!(bare
            .roles
            .iter()
            .any(|role| role.role == "Agent context database"));
        for query in ["postgres database", "sqlite"] {
            let plan = plan_stack(&strict, query, None);
            eprintln!(
                "PLAN free_only {query}: {:?} gaps={:?}",
                names_of(&plan),
                plan.gaps
            );
            assert!(names_of(&plan).is_empty(), "{query}");
            assert!(relevant_order(&strict, query).is_empty(), "{query}");
        }
        let crm = plan_stack(&tools, "build a CRM for a small business", None);
        let crm_names = names_of(&crm);
        eprintln!("PLAN crm: {crm_names:?}");
        assert!(
            crm_names.iter().any(|name| name == "trycompai/crm"),
            "{crm_names:?}"
        );
        assert!(!crm_names.iter().any(|name| name == "n8n"), "{crm_names:?}");
        let local = plan_stack(&tools, "run a local AI model", None);
        let local_names = names_of(&local);
        eprintln!("PLAN local model: {local_names:?}");
        assert!(
            local_names.first().map(String::as_str) == Some("Ollama"),
            "{local_names:?}"
        );
        let local_llm = relevant_order(&tools, "run a local llm");
        let local_names: Vec<_> = local_llm
            .iter()
            .take(8)
            .map(|index| tools[*index].name.as_str())
            .collect();
        eprintln!("SEARCH local llm: {local_names:?}");
        assert!(
            !local_names.iter().any(|name| {
                [
                    "Pascal Editor",
                    "Aider",
                    "Vane",
                    "ComfyUI",
                    "VoiceStudio",
                    "meetily",
                ]
                .contains(name)
            }),
            "{local_names:?}"
        );
        assert!(local_names.contains(&"Ollama") || local_names.contains(&"LM Studio"));
        for (label, goal) in [
            ("game", "3D racing game for Windows"),
            ("payments", "add payments to a website"),
            ("backups", "automate file backups"),
            ("discord", "build a Discord bot"),
            ("faces", "detect faces in photos"),
        ] {
            let plan = plan_stack(&tools, goal, None);
            eprintln!("PLAN {label}: {:?}", names_of(&plan));
        }
        let searches = [
            ("color grade footage", &["Blender"][..]),
            ("make a desktop app", &["Tauri"][..]),
            ("compress images", &["ImageMagick"][..]),
            ("add a database to my app", &["Supabase"][..]),
            ("build a chatbot for my website", &["Dify"][..]),
            ("make a game", &["Godot"][..]),
            ("edit a wedding video", &["Blender"][..]),
            ("turn a logo into a vector", &["Inkscape"][..]),
            ("make a low resolution photo sharper", &["Real-ESRGAN"][..]),
            (
                "scan a website for vulnerabilities",
                &["Shannon", "Strix"][..],
            ),
            ("automate tasks between apps", &["n8n"][..]),
        ];
        for (query, wants) in searches {
            let order = route_order(&tools, query);
            let names: Vec<_> = order
                .iter()
                .take(3)
                .map(|i| tools[*i].name.as_str())
                .collect();
            eprintln!("SEARCH {query}: {names:?}");
            assert!(
                wants.iter().any(|want| names.contains(want)),
                "{query}: {names:?}"
            );
            let lead = [
                "turn a logo into a vector",
                "make a low resolution photo sharper",
                "scan a website for vulnerabilities",
                "automate tasks between apps",
            ];
            if lead.contains(&query) {
                assert!(
                    names.first().is_some_and(|name| wants.contains(name)),
                    "{query} should lead with the fitting tool: {names:?}"
                );
            }
        }
        let order = route_order(&tools, "design tool");
        let top: Vec<_> = order
            .iter()
            .take(5)
            .map(|index| tools[*index].name.as_str())
            .collect();
        assert!(
            !top.iter()
                .any(|name| *name == "BlueTeam-Tools" || *name == "RedTeam-Tools"),
            "{top:?}"
        );
        assert!(
            top.iter().any(|name| {
                *name == "Figma" || *name == "Google Stitch" || *name == "Inkscape"
            }),
            "{top:?}"
        );
        let paid: Vec<_> = tools
            .iter()
            .filter(|tool| crate::cost_match(tool, "paid"))
            .cloned()
            .collect();
        assert!(
            paid.iter()
                .all(|tool| !crate::mentions_query(tool, "design tool")),
            "a paid tool mentions design: {:?}",
            paid.iter()
                .filter(|tool| crate::mentions_query(tool, "design tool"))
                .map(|tool| tool.name.as_str())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn search_and_route_lead_with_the_tool_that_does_the_job() {
        let tools = bundled_tools();
        let search = [
            ("schedule social media posts", &["Postiz"][..]),
            ("make a desktop app", &["Tauri"][..]),
            ("track website analytics", &["Plausible"][..]),
            ("convert a video to mp4", &["FFmpeg"][..]),
            ("animate a character", &["Blender"][..]),
            ("make a game", &["Godot"][..]),
            ("scrape instagram", &["instagrapi"][..]),
            ("make a presentation", &["ppt-master", "Presenton"][..]),
            (
                "build an MCP server",
                &["MCP TypeScript SDK", "MCP Python SDK"][..],
            ),
        ];
        for (query, wants) in search {
            let order = route_order(&tools, query);
            let name = order
                .first()
                .map(|index| tools[*index].name.as_str())
                .unwrap_or("");
            assert!(
                wants.contains(&name),
                "search {query}: {name}, want {wants:?}"
            );
        }
        let routes = [
            // Both clone a voice: VoiceStudio runs locally, ElevenLabs is a
            // hosted service with a free tier.
            ("clone someone's voice", &["VoiceStudio", "ElevenLabs"][..]),
            ("store passwords safely", &["Bitwarden"][..]),
            ("compress images", &["ImageMagick"][..]),
            ("put 3d on a website", &["three.js"][..]),
        ];
        for (query, wants) in routes {
            let order = relevant_order(&tools, query);
            let name = order
                .first()
                .map(|index| tools[*index].name.as_str())
                .unwrap_or("");
            assert!(!order.is_empty(), "route {query} was empty");
            assert!(
                wants.contains(&name),
                "route {query}: {name}, want {wants:?}"
            );
        }
    }

    #[test]
    fn a_deleted_repo_is_not_a_route_pick() {
        let tools = bundled_tools();
        let query = "collect suggestions from the public with a form";
        // The search itself still ranks it, so this test checks the filter.
        let ranked: Vec<&str> = route_order(&tools, query)
            .iter()
            .map(|index| tools[*index].name.as_str())
            .collect();
        assert!(ranked.contains(&"instagram-scraper"), "{ranked:?}");
        let order = relevant_order(&tools, query);
        let names: Vec<&str> = order.iter().map(|index| tools[*index].name.as_str()).collect();
        assert!(!names.contains(&"instagram-scraper"), "{names:?}");
    }

    #[test]
    fn a_deleted_repo_is_not_a_pick_when_the_plan_has_roles() {
        let goal = "scrape instagram";
        let tools = bundled_tools();
        let ranked: Vec<&str> = route_order(&tools, goal)
            .iter()
            .map(|index| tools[*index].name.as_str())
            .collect();
        assert!(ranked.contains(&"instagram-scraper"), "{ranked:?}");
        let plan = plan_stack(&tools, goal, None);
        assert!(!plan.roles.is_empty(), "the plan has roles");
        for role in &plan.roles {
            assert_ne!(role.pick, "instagram-scraper", "{plan:?}");
            assert_ne!(role.backup.as_deref(), Some("instagram-scraper"), "{plan:?}");
        }
        let order = relevant_order(&tools, goal);
        let names: Vec<&str> = order.iter().map(|index| tools[*index].name.as_str()).collect();
        assert!(!names.contains(&"instagram-scraper"), "{names:?}");
    }
}
