// Shelf, category and cost tables, and the shared view state.

const SHELVES = [
  ["A", "Claude Code skills & plugins"],
  ["B", "Model runners & AI platforms"],
  ["C", "Agents, MCP & context tools"],
  ["D", "Browser & web data"],
  ["E", "Video, image & creative"],
  ["F", "Finance & trading"],
  ["G", "Security: defensive"],
  ["H", "Business & productivity"],
  ["I", "Instagram & social"],
  ["J", "Learning & research"],
  ["K", "System & devices"],
  ["L", "Security: red team"],
  ["M", "OSINT & intel"],
  ["N", "LoRAs for ComfyUI"],
];

const CATS = [
  ["", "Everything", "#0e1116", "grid"],
  ["3d", "3D", "#d23a0a", "cube"],
  ["animation", "Animation", "#d6337a", "layers"],
  ["video", "Video", "#2f5bea", "film"],
  ["pictures", "Pictures", "#0f9d77", "image"],
  ["voice", "Voice", "#7a4dff", "mic"],
  ["memory", "Memory", "#0b8fb3", "db"],
  ["coding", "Coding", "#1f2937", "code"],
  ["connectors", "Connectors", "#c27a00", "plug"],
  ["design", "Design", "#e0457b", "palette"],
  ["agents", "Agents", "#3c6e47", "bot"],
  ["skills", "Skills", "#8a5cf6", "spark"],
  ["money", "Money", "#2b8a3e", "coin"],
  ["web", "Web", "#1971c2", "globe"],
  ["safety", "Safety", "#b42318", "shield"],
];

const KIND_LABEL = { skill: "Skill", tool: "Tool", app: "App", model: "Model", mcp: "Connector", library: "Library" };
const KIND_FACE = { skill: "Skill", tool: "Tool", app: "App", model: "AI model", mcp: "Add-on (MCP)", library: "Library" };

// Views that are not the main list. "trending", "myskills" and "kit" can be in the URL.
const VIEWS = ["trending", "myskills", "kit"];

const state = { tools: [], unusable: new Set(), cat: "", q: "", cost: "", shut: new Set(), allShut: false, active: "", meaning: null, list: null, view: "shelf", trend: { data: null, error: "", loading: false, scope: "ai", period: "week" } };
const TREND_PERIODS = [
  ["week", "This week", "Stars gained in the last 7 days"],
  ["month", "This month", "Stars gained in the last 30 days"],
  ["year", "New this year", "Repos created this year, by stars"],
  ["ever", "Most starred ever", "All-time stars"],
];
const COST_FILTERS = new Set(["free", "free_only", "freemium", "paid", "unknown"]);
const COST_CHIPS = [["", "All"], ["free", "Free"], ["free_only", "Free only"], ["freemium", "Freemium"], ["paid", "Paid"], ["unknown", "Unknown"]];
let jumpTo = "";
let ownHash = "";
const PLACEHOLDER = "Search or describe what you want to make";

// Motion (motion.js): only an action a pointer started animates. Ctrl K,
// typing and Enter stay instant.
let lastInput = "pointer";
window.addEventListener("pointerdown", () => { lastInput = "pointer"; }, true);
window.addEventListener("keydown", () => { lastInput = "key"; }, true);
function pointerStarted() { return motion.animates(lastInput); }
function reduceMotion() { return window.matchMedia("(prefers-reduced-motion: reduce)").matches; }
