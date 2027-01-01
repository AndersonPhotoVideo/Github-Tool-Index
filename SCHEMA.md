# tools.jsonl schema

One JSON object per line. This file is the list. The shelf page reads it.
Agents grep it. Do not split an entry across lines.

`kind` and `topics` were added so a person can browse. Older fields are
unchanged. A consumer that only knows the old fields can ignore the new ones.

## Fields that were already here

| Field | Type | Required | What it is |
| --- | --- | --- | --- |
| `name` | string | yes | The name on the shelf |
| `repo` | string | yes | `owner/name`, or `""` when there is no public repo |
| `shelf` | string or null | yes | Letter A–N from the inventory. Null for the four design entries that never got a letter |
| `category` | string | yes | The shelf title. One spelling per shelf letter. The four design entries with no letter are filed under `Learning, research & knowledge`, where the inventory filed GSAP from the same design reel |
| `summary` | string | yes | One line |
| `description` | string | yes | The researched description |
| `how_used` | string | yes | How a person uses it |
| `keywords` | array of strings | yes | Search words |
| `note` | string | no | Caveat: deleted repo, archive, duplicate, license, identity |

## Fields added for browsing

| Field | Type | Required | What it is |
| --- | --- | --- | --- |
| `kind` | string | yes | What sort of thing it is. One of `skill`, `tool`, `app`, `model`, `mcp`, `library` |
| `topics` | array of strings | yes | Plain-language groups. The first id is its home on the unfiltered shelf. Later ids are extra boxes it also belongs in |
| `details` | string | yes | Plain-English breakdown. Built from the description, the how-it's-used line, and the repo README when that page could be read |
| `use_cases` | array of strings | yes | Short use cases taken from those same sources |
| `build_ideas` | array of strings | yes | Project ideas that stay inside the jobs the entry already lists |
| `pairs_with` | array of strings | yes | Names of other entries a person really uses together with this one: one feeds the other, runs inside it, or covers the next step. Not a list of similar tools. Empty when there is no real partner |
| `use_when` | array of strings | yes | 4 to 7 short phrases a person would say when they need this tool, before they know it exists, such as `rest sore hands by talking instead of typing`. Search compares a query with each phrase on its own |
| `content_status` | string | yes | `full` when the repo README was read for this pass, `partial` when it was not |
| `on_pc` | boolean | no | Not stored in the shared list. Each person keeps their own `on-this-pc.txt` (one tool name per line) in `%LOCALAPPDATA%\ToolShelf`, and the shelf then says "On your PC" for those tools. See `docs/YOUR-OWN-SHELF.md` |
| `unchecked` | boolean | no | Never set in the shared list. The app sets it on a repo a person added themselves, such as from Trending, and stores those in their own `my-tools.jsonl` |
| `mine` | boolean | no | Never set in the shared list. The app and the router set it, in memory only, on an entry that is also in a skills folder the person added (My skills). Nothing writes it to `tools.jsonl` |
| `local_path` | string | no | Never set in the shared list. The skill's folder on the person's own computer, set in memory next to `mine`. It is never written to `tools.jsonl`, the bundled list, or any file inside a project |
| `link` | string | no | A page when the entry is not a GitHub `owner/name`, such as a Hugging Face model or a product site |
| `outcomes` | array of strings | no | Plain-language jobs the entry delivers, such as `game physics` or `website builder`. Routing uses these. The shelf does not browse by them |
| `cost` | string | yes | What it costs to use. One of `free`, `freemium`, `paid`, `unknown` |
| `cost_note` | string | yes | One sentence on why that value was chosen |
| `cost_source` | string | yes | The page that decision came from: a license file, the GitHub license API via the repo page, or the official pricing page |
| `schema_version` | integer | no | Only for a list that older apps cannot read. Today's apps read version 1. An app that meets a higher number keeps the list it has and asks the person to update the app |

How to write `use_when` for a new entry:

- Start with the plainest words for its main job, then other jobs, problems it ends, and everyday wordings.
- 4 to 12 words each, no full stop, and never the tool's own name. Name the host product or maker when people ask by it ("give Blender ...").
- Only jobs the entry's own text supports. A phrase that promises more sends people to the wrong tool.

`tests/check_index.py` checks the counts, the lengths, and that every pair is on the shelf.

`mine` and `local_path` are personal. A test parses every line of `tools.jsonl` and fails if either is set. Own skills are read from the person's folders each session (see `docs/YOUR-OWN-SHELF.md`); one with the same name as a `skill` entry marks that entry, and one with the same name as any other kind is added as its own entry named `<name> (your skill)`.

`free` means you can use it at no cost and the maker does not sell a paid plan, paid hosted product, paid credits, or paid tier for it. An open-source license alone is not enough: it says the code can be used at no cost, not whether the maker also sells a paid way to use the same tool.
`freemium` means you can use it at no cost (a free plan, a free self-hosted copy, or a free local app) and the maker also sells a paid plan, paid hosted version, paid credits, or paid tier.
`paid` means you have to pay before you can use it. There is no free plan and no free self-host.
`unknown` is only for an entry whose price cannot be read from a public page. A missing software license is about reuse rights, not about the price. A public page anyone can read at no charge is `free` when the maker does not also sell a paid plan.

The stored tag is one of those four. A search filter uses the same words, plus one extra:

- `cost=free` means usable at no cost. That includes the `free` tag and the `freemium` tag, because a free plan or free self-hosting can be used without paying. Each result still carries its own tag, so you can see which is which.
- `cost=free_only` is the strict `free` tag.
- `cost=freemium`, `cost=paid`, and `cost=unknown` match that tag alone.

A filtered search that shares no words with a tool returns no picks. It does not return an unrelated tool that merely has the tag. Tools tagged `unknown` that do match the query are listed beside the result, not dropped without a word.

`mcp` is a connector (a Model Context Protocol server). The page says
"Connector" so the screen stays in plain words. The file keeps `mcp` because
that is the name agents already search for.

### Topic ids

Defined in `design/topics.json`, in shelf order:

Making things: `3d`, `animation`, `video`, `pictures`, `looks`, `voice`, `design`

AI helpers: `skills`, `agents`, `coding`, `models`, `memory`, `connectors`

Other tools: `web`, `business`, `social`, `money`, `learn`, `computer`,
`safety`, `testing`, `intel`

3D is one box among these. Animation, Video, Voice, Memory, Coding, and
Connectors are the same kind of box: tap one and the shelf hides the rest.
A tool can sit in several. Blender is in 3D, Animation, and Video.

An entry can sit in more than one. Blender's home is `3d`, and it is also
`pictures`. ComfyUI's home is `pictures`, and it is also `3d`, because its
own description says it generates 3D models.

The 3D box is every entry whose `topics` include `3d`. Animation, Video,
Voice, Memory, Coding, and Connectors are locked the same way in
`tests/check_index.py`.

### How tags were chosen

`scripts/tag_entries.py` is the rule list. Running it again rewrites `kind`
and `topics` and leaves the other fields alone. After any edit, run:

```bash
python3 tests/check_index.py
```

The test keeps a per-entry hash of the original fields in
`tests/original_baseline.json`. Editing a description, name, repo, or
keyword of an entry that is already in that file fails the check until
the baseline is rewritten from a review of that edit (`python3
tests/check_index.py --write-baseline`). Adding an entry does not fail
the count check. Removing one does.

## Example

```json
{"name": "Blender", "repo": "blender/blender", "shelf": "E", "category": "Video, image & creative", "summary": "Blender is the free and open-source 3D creation suite.", "description": "…", "how_used": "…", "keywords": ["3D creation"], "kind": "app", "topics": ["3d", "pictures"]}
```

## For agents

Search `keywords`, `description`, and `how_used` first, as `AGENTS.md` says.
`topics` is a browse aid, not a reason to skip a keyword match. Do not invent
entries. Do not install anything from this list until the person you are working for says yes.
