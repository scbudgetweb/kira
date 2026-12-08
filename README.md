# Kira

A small, self-hosted alternative to Jira and Confluence for one person. You get kanban boards, epics, stories, tasks and bugs, plus a Markdown docs space for every project. It runs locally and Claude Code can drive it through MCP.

Kira is built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React, Tailwind and daisyUI.

![The Kira board](.github/screenshots/board.png)

## Features

- **Projects** with short keys (`KIRA`), so issues read `KIRA-12`. There are no teams or permissions; it's just you.
- **Issues:** epics, stories, tasks and bugs, each with a priority. Stories, tasks and bugs can belong to an epic, and an epic shows its progress.
- **Kanban board:** drag cards between and within columns. Every project starts with the statuses New, In Progress and Complete, and you can rename, reorder, add or remove them.
- **Docs:** a page tree of GitHub-flavoured Markdown per project. It has a live preview, image paste and upload, and links issue keys like `KIRA-12` automatically.
- **Download docs** as a single Markdown file, or as a zip of Markdown files with the images included. Use it for investors, or hand it over and commit it to a repo.
- **Jira-style links:** `/browse/KIRA-12` opens the issue.
- **Settings in the UI:** app name, theme (12 daisyUI themes) and logo upload.
- **Claude Code integration:** a built-in MCP server lets Claude list, create and update projects, issues and docs pages from any folder on your machine.

| Issue with its epic progress | Docs |
| --- | --- |
| ![An epic](.github/screenshots/issue.png) | ![A docs page](.github/screenshots/docs.png) |

## Getting started

You need:

- Rust 1.99+
- Node.js 22+
- PostgreSQL

```bash
git clone https://github.com/scbudgetweb/kira.git && cd kira
cp .env.example .env
cargo run -- key:generate
```

Create a database and point `DATABASE_URL` in `.env` at it. Then run:

```bash
npm install
cargo run -- migrate --seed   # creates the tables and loads the example project
npm run dev                   # the Rust server, queue worker and Vite together
```

Open <http://localhost:8000>.

The seeder loads **Kira's own project**: the epics and stories it was built from, and its documentation (overview, architecture, data model, decisions). That way you have something real to click through straight away. Delete the project whenever you like. Seeding again skips it if a `KIRA` project already exists.

### Using Laravel Herd

If Herd serves Kira at `https://kira.test`, set `APP_URL=https://kira.test` in `.env`. Kira trusts Herd's local proxy, so redirects stay on HTTPS. If you use Herd's PostgreSQL and the connection times out, use `[::1]` instead of `127.0.0.1` in `DATABASE_URL`. Another service may be holding IPv4 port 5432.

## Claude Code (MCP)

Kira serves an MCP endpoint at `/api/mcp`. **Settings → Connect Claude Code** shows the exact command for your install. With the default setup, run:

```bash
claude mcp add --scope user --transport http kira http://localhost:8000/api/mcp
```

Then ask Claude things like "track this plan in Kira", "what's left in KIRA?" or "move KIRA-12 to Complete".

| Tools | |
| --- | --- |
| Projects | `list_projects`, `create_project` |
| Issues | `list_issues`, `get_issue`, `create_issue`, `update_issue` |
| Docs | `list_pages`, `get_page`, `create_page`, `update_page` |

The tools use the same validation as the web UI. There are no delete tools; deleting happens in the browser.

> **Kira has no login.** It's meant to run on your own machine. Don't expose it to a network you don't trust.

## Development

| Task | Command |
| --- | --- |
| Run tests | `cargo test` |
| Lint Rust | `cargo clippy --all-targets` |
| Format Rust | `cargo fmt` |
| Type-check the frontend | `npm run types:check` |
| Lint/format the frontend | `npm run check` / `npm run check:fix` |
| Build the frontend | `npm run build` |

Tests run against an isolated copy of the database and roll back automatically. **Don't run `migrate:fresh` on a database with data you care about**, because it drops every table.

The code is laid out like a Laravel app:

- `src/http/handlers/`: request handlers
- `src/models/`: models
- `src/mcp/`: MCP tools
- `resources/js/pages/`: the React pages
- `database/migrations/`: migrations

The architecture and decisions are in the KIRA project's docs once it's seeded.

## Licence

[MIT](LICENSE.md)
