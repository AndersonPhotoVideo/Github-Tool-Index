# Shelf design

The page is a contact sheet on a warm studio wall: paper cards, a dark
print rule, and one pigment per box. It is for a person who works with
pictures and wants one obvious tap. It is not a dashboard.

On Windows, double-click `Tool Shelf.html` at the top of this folder. It opens in Chrome or Edge from a path such as `C:\Users\Tyler Anderson\...`, with no server. On a Mac or Linux, double-click the same file. The optional developer server is `open-shelf.cmd` (Windows) or `./open-shelf.sh` (Mac or Linux), then http://localhost:8790/viewer/ . Port 8765 belongs to Winston.

## Tokens

`design/tokens.css` is the source. Do not invent a second palette in a component.

### Color

| Token | Value | Use |
| --- | --- | --- |
| `--ink` | `#1c1612` | Text, rules, the "show everything" button |
| `--ink-soft` | `#5e534a` | Hints and counts |
| `--ink-faint` | `#8a7d72` | Placeholder |
| `--paper` | `#f4efe6` | Page wash behind cards, rarely used alone |
| `--paper-raised` | `#fbf7f1` | Cards, tiles, the search box |
| `--wall` | `#e4dcd0` | Page background |
| `--line` | `#d2c7b8` | Quiet dividers |
| `--line-strong` | `#1c1612` | Search border, tile border |
| `--safelight` | `#9e3412` | The small red label in the header, and focus |
| `--link` | `#1d4e63` | Repo links. A cyanotype blue, used only for links |
| `--warning-bg` | `#f6e2c4` | "Heads up" chips |
| `--warning-ink` | `#6b3a12` | Text on that chip |
| `--focus` | `#9e3412` | Keyboard focus ring |

Each category has its own `--pigment`, listed in `design/topics.json`.
Pigments are dark enough that cream text on a selected tile stays readable.
Unselected tiles stay paper, with a pigment stripe on the left.

### Type

| Token | Face | Use |
| --- | --- | --- |
| `--font-display` | Fraunces 600 | The title, group names, card names |
| `--font-body` | Atkinson Hyperlegible | Everything a person has to read or tap |

The title is italic. Names on cards are roman, so a long list stays easy to scan.
Atkinson Hyperlegible is the body face because letter shapes stay distinct.

Both faces are SIL Open Font License. Files and notices:

- `design/fonts/fraunces-600.woff2`, `fraunces-600i.woff2`, `OFL.txt` (Fraunces Project Authors)
- `design/fonts/atkinson-400.woff2`, `atkinson-700.woff2`, `OFL-atkinson.txt` (Braille Institute of America, Inc.)

### Space and size

| Token | Value |
| --- | --- |
| `--space-1` | 4px |
| `--space-2` | 8px |
| `--space-3` | 12px |
| `--space-4` | 16px |
| `--space-5` | 24px |
| `--space-6` | 32px |
| `--space-7` | 48px |
| `--space-8` | 64px |
| `--radius-s` | 8px |
| `--radius-m` | 12px |
| `--radius-l` | 18px |
| `--tap` | 48px minimum button height |
| `--measure` | 1120px page width |
| `--shadow` | a short warm shadow under cards |

## Components

Styles live in `design/components.css`. The shelf page only places them.

### Tile

The category box. One tap selects only that category when it is the first
choice. Another tap adds a second category. Tap a selected box to remove it.

```html
<button class="tile" type="button" aria-pressed="false" style="--pigment:#7A3E12">
  <svg class="icon" aria-hidden="true"></svg>
  <span class="tile__text">
    <span class="tile__label">3D</span>
    <span class="tile__hint">Meshes, depth, and 3D apps</span>
  </span>
  <span class="tile__count">10</span>
</button>
```

Pressed tiles fill with `--pigment` and use cream text.

After one or more boxes are chosen, the full grid folds away. A row shows
the chosen boxes, **Add another box**, and **Show everything**. The tools
sit right under that row. `Add another box` opens the grid again.

### Chip

A small label on a card. Kind uses `.chip`. A warning uses `.chip.chip--warn`.

Plain words on the chip: Skill, Tool, App, Model, Connector, Library.
The file still stores `mcp` for Connector.

### Section

A group that folds. **Open all** and **Fold all** sit above the groups.
`?folded=1` opens the page with every group shut.

```html
<section class="section">
  <button class="section__toggle" type="button" aria-expanded="true">
    <span class="section__name">3D</span>
    <span class="section__count">10</span>
    <span class="section__chevron" aria-hidden="true"></span>
  </button>
  <div class="section__body"><!-- cards --></div>
</section>
```

Add `is-shut` to hide `.section__body`. On a wide screen the body is two columns.
On a phone it is one.

### Card

One tool. The summary is always visible. **More about this** holds how it is
used, the longer description, keywords, and any note.

```html
<article class="card" style="--pigment:#7A3E12">
  <div class="card__top">
    <span class="chip">App</span>
    <span class="chip chip--warn">Repo is archived</span>
  </div>
  <h3 class="card__name">Blender</h3>
  <p class="card__summary">One sentence.</p>
  <p class="card__also">Also in Pictures &amp; video</p>
  <a class="card__link" href="https://github.com/blender/blender">blender/blender</a>
  <details class="more">
    <summary>More about this</summary>
  </details>
</article>
```

### Search

One box. It narrows whatever boxes are selected. It does not pick a category.
The category tiles are the only filter. Boxes are grouped into Making things,
AI helpers, and Other tools. Animation, Video, Voice, Memory, Coding, and
Connectors sit beside 3D. A tool can be in more than one box.

Search keeps exact words first. A second pass compares word vectors
(counts of the words in the name, keywords, and description) and adds up
to six **Close matches** from the boxes you already chose. Money plus
"photo into a mesh" stays empty. 3D plus that phrase stays inside 3D.

```html
<label class="search-label" for="q">Search</label>
<input id="q" class="search" type="search" placeholder="Try blender or animation" />
```

### Button

`.button` is the outline button (Open all, Fold all, Add another box).
`.button.button--solid` is the ink button (Show everything).
`.button.button--quiet` is the text button (Copy link).

## Writing on the page

- Labels are everyday words. Shelf letters stay in the data file, not on the page.
- One sentence under the title tells the person what a tap does.
- Warnings from `note` show on the card when the repo was deleted, archived,
  dormant, proprietary, experimental, or a known duplicate. The full note
  is inside More about this.

## Address bar

`viewer/?cat=3d` is only the 3D box.
`viewer/?cat=3d,pictures` is those two boxes, and nothing else.
`viewer/?q=mesh` adds a search.
`viewer/?cat=3d&folded=1` is the 3D box with groups folded.

Copy link copies that address.
