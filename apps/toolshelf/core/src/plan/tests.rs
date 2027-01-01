use super::*;
use crate::bundled_tools;

#[test]
fn a_plan_for_a_job_nothing_fits_does_not_claim_a_sure_pick() {
    let tools = bundled_tools();
    for goal in ["bake a sourdough bread", "train my dog to sit", "learn to play the guitar"] {
        let plan = plan_stack(&tools, goal, None);
        for role in &plan.roles {
            assert!(role.confidence <= 0.2, "{goal}: {} at {}", role.pick, role.confidence);
        }
    }
}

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

/// A web app is a website by another name: it needs the same backend and
/// hosting. "an app ... to place orders online" used to plan only Payments.
#[test]
fn a_web_app_gets_the_parts_a_website_gets() {
    for goal in [
        "build an app for a coffee shop so customers can place orders online (menu, cart, checkout/payment, order queue for staff)",
        "build a web app where people order food",
        "make an online store for my bakery",
    ] {
        let got = picks(goal);
        assert!(got.iter().any(|pick| pick == "Supabase"), "{goal}: {got:?}");
        assert!(got.iter().any(|pick| pick == "Coolify"), "{goal}: {got:?}");
    }
    let got = picks("build an app for a coffee shop so customers can place orders online (menu, cart, checkout/payment, order queue for staff)");
    assert!(got.iter().any(|pick| pick == "Stripe"), "{got:?}");
}

/// An app tied to a shop's existing systems gets an integration layer, and
/// the inventory and sales system is named as a gap while the shelf has none,
/// whichever brand the shop runs. These used to vanish from the plan.
#[test]
fn an_app_tied_to_existing_systems_gets_an_integration_and_names_the_gap() {
    for goal in [
        "build an online ordering app for a coffee shop that syncs with our inventory and sales system",
        "build an app for a coffee shop so customers can place orders online that sends orders to our Toast POS",
        "build a web app for my store that integrates with our point of sale",
    ] {
        let plan = plan_stack(&bundled_tools(), goal, None);
        let names: Vec<&str> = plan.roles.iter().map(|role| role.pick.as_str()).collect();
        assert!(
            names.iter().any(|pick| *pick == "n8n" || *pick == "Zapier"),
            "{goal}: {names:?}"
        );
        assert!(
            plan.gaps.iter().any(|gap| gap.to_lowercase().contains("inventory")),
            "{goal}: gaps {:?}",
            plan.gaps
        );
    }
}

/// The job a plan is for is a gap when nothing on the shelf does it, not
/// silently dropped.
#[test]
fn a_job_clause_nothing_does_is_a_gap() {
    let plan = plan_stack(
        &bundled_tools(),
        "build a website that knits wool sweaters",
        None,
    );
    assert!(!plan.gaps.is_empty(), "{:?}", plan.roles);
}

/// The web-app plan names the framework the app is written in.
#[test]
fn a_web_app_plan_names_its_framework() {
    let got = picks("build a web app where people order food");
    assert!(got.iter().any(|pick| pick == "Next.js"), "{got:?}");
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
            &["DaVinci Resolve MCP", "Blender"][..],
            &["Instagirl WAN 2.2", "ImageMagick"][..],
        ),
        (
            "grade the color of a film",
            &["DaVinci Resolve MCP", "Blender"][..],
            &["Instagirl WAN 2.2", "ImageMagick"][..],
        ),
        (
            "animate a character",
            &["Blender", "Mixamo"][..],
            &["Open LLM VTuber", "Cactus Compute"][..],
        ),
        (
            "bring a character to life with animation",
            &["Blender", "Mixamo"][..],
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
        // DaVinci Resolve is the grading tool; Blender was the stand-in before it joined.
        ("color grade footage", &["DaVinci Resolve MCP", "Blender"][..]),
        ("make a desktop app", &["Tauri"][..]),
        ("compress images", &["ImageMagick"][..]),
        ("add a database to my app", &["Supabase"][..]),
        ("build a chatbot for my website", &["Dify"][..]),
        ("make a game", &["Godot"][..]),
        ("edit a wedding video", &["Blender"][..]),
        ("turn a logo into a vector", &["Inkscape"][..]),
        ("make a low resolution photo sharper", &["Real-ESRGAN"][..]),
        // Nuclei is a vulnerability scanner; held_out_jobs.rs accepts it for
        // the same job.
        (
            "scan a website for vulnerabilities",
            &["Nuclei", "Shannon", "Strix"][..],
        ),
        // Zapier and n8n do the same job: one hosted, one you can run yourself.
        ("automate tasks between apps", &["n8n", "Zapier"][..]),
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
        ("animate a character", &["Blender", "Mixamo"][..]),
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

/// "Model a stylized 3D scene in Blender" used to plan nothing at all: no
/// part of the planner looked at the tools a goal names.
#[test]
fn a_tool_named_in_the_goal_is_always_in_the_plan() {
    for (goal, want) in [
        ("Model a stylized 3D scene in Blender", &["Blender"][..]),
        ("make a product render in blender", &["Blender"]),
        ("make a spooky forest in Blender that looks hand painted", &["Blender"]),
        ("edit a podcast with FFmpeg and Whisper", &["FFmpeg", "Whisper"]),
        ("make an animated short with Blender and ComfyUI", &["Blender", "ComfyUI"]),
        ("edit my photos in ComfyUI", &["ComfyUI"]),
        ("use Blender MCP to build a castle", &["Blender MCP"]),
        ("build a website with Penpot, Supabase, Next.js, GSAP, three.js, Stripe and Plausible",
            &["Penpot", "Supabase", "Next.js", "GSAP", "three.js", "Stripe", "Plausible"]),
    ] {
        let plan = plan_stack(&bundled_tools(), goal, None);
        for name in want {
            assert!(plan.roles.iter().any(|role| role.pick == *name), "{goal}: no {name} in {plan:?}");
        }
        assert!(plan.gaps.is_empty(), "{goal}: {:?}", plan.gaps);
        let order: Vec<String> = plan.roles.iter().map(|role| role.role.clone()).collect();
        assert_eq!(plan.build_order, order, "{goal}");
    }
}

#[test]
fn a_named_tool_in_the_constraints_counts_too() {
    let tools = bundled_tools();
    let plan = plan_stack(&tools, "make a castle", Some("use Blender"));
    assert!(plan.roles.iter().any(|role| role.pick == "Blender"), "{plan:?}");
    let plan = plan_stack(&tools, "build a website", Some("no Figma"));
    for role in &plan.roles {
        assert!(role.pick != "Figma" && role.backup.as_deref() != Some("Figma"), "{plan:?}");
    }
}

/// Naming a tool adds it. The other parts of the job stay.
#[test]
fn a_named_tool_keeps_the_rest_of_the_plan() {
    let got = picks("build a website in Next.js with GSAP");
    for name in ["Next.js", "GSAP", "Supabase", "Coolify"] {
        assert!(got.iter().any(|pick| pick == name), "no {name}: {got:?}");
    }
}

/// The tool the person named takes the part, and the planner's own choice
/// becomes the backup.
#[test]
fn a_named_tool_that_was_the_backup_becomes_the_pick() {
    let tools = bundled_tools();
    for goal in ["build a website", "make a youtube video"] {
        let plain = plan_stack(&tools, goal, None);
        let part = plain.roles.iter().find(|role| role.backup.is_some()).expect("a part with a backup");
        let backup = part.backup.clone().unwrap();
        let plan = plan_stack(&tools, &format!("{goal} with {backup}"), None);
        let now = plan.roles.iter().find(|role| role.role == part.role).expect("the part is still there");
        assert_eq!(now.pick, backup, "{goal}: {plan:?}");
        assert_eq!(plan.roles.iter().filter(|role| role.pick == backup).count(), 1, "{goal}: {plan:?}");
    }
}

#[test]
fn a_tool_the_goal_rules_out_is_never_picked() {
    let plan = plan_stack(&bundled_tools(), "make a 3D scene without Blender", None);
    assert!(plan.roles.iter().any(|role| role.pick == "Houdini"), "the next best one: {plan:?}");
    for role in &plan.roles {
        assert!(role.pick != "Blender" && role.backup.as_deref() != Some("Blender"), "{plan:?}");
    }
    let got = picks("make a 3D scene in Houdini instead of Blender");
    assert!(got.iter().any(|pick| pick == "Houdini"), "{got:?}");
    assert!(!got.iter().any(|pick| pick == "Blender"), "{got:?}");
}

#[test]
fn a_named_program_the_shelf_lacks_is_a_gap() {
    let mut tools = bundled_tools();
    tools.retain(|tool| tool.name != "Adobe Photoshop");
    let plan = plan_stack(&tools, "retouch portraits in photoshop", None);
    assert!(plan.gaps.iter().any(|gap| gap.contains("Adobe Photoshop")), "{plan:?}");
}

/// A 3D scene is a job of its own, with or without a tool named.
#[test]
fn a_3d_scene_gets_a_3d_program() {
    for goal in ["model a stylized 3d scene", "make a 3D environment of a castle", "a product render of my mug"] {
        let got = picks(goal);
        assert!(got.iter().any(|pick| pick == "Blender"), "{goal}: {got:?}");
    }
}
