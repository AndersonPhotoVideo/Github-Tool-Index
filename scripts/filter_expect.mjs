import { readFileSync } from "node:fs";
import { filterEntries } from "../viewer/filter.js";

const root = new URL("..", import.meta.url);
const entries = readFileSync(new URL("../tools.jsonl", import.meta.url), "utf8")
  .split(/\r?\n/)
  .filter((line) => line.trim())
  .map((line) => JSON.parse(line));
const cases = JSON.parse(readFileSync(new URL("../apps/toolshelf/fixtures/filter_cases.json", import.meta.url), "utf8"));
const expected = cases.map((item) => ({
  cats: item.cats,
  q: item.q,
  cost: item.cost || "",
  names: filterEntries(entries, { cats: item.cats, q: item.q, cost: item.cost || "" }).map((entry) => entry.name),
}));
process.stdout.write(JSON.stringify(expected));
void root;
