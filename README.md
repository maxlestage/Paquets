<div align="center">

[![Paquets: the simplest full-stack framework for Rust](https://raw.githubusercontent.com/maxlestage/Paquets/master/site/public/assets/og-image.png)](https://paquets-90dfc06b6fea.herokuapp.com/)

# 📦 Paquets

**The simplest full-stack framework for Rust.**

Server, security, database, REST API, SEO pages and WebAssembly islands: one crate, one import, one `App`.

[![crates.io](https://img.shields.io/crates/v/paquets.svg)](https://crates.io/crates/paquets)
[![docs.rs](https://img.shields.io/docsrs/paquets)](https://docs.rs/paquets)
[![License: proprietary](https://img.shields.io/badge/license-proprietary-2a2a2e.svg)](#license)

**English** · [Français](README.fr.md) · [Español](README.es.md)

[Website & documentation](https://paquets-90dfc06b6fea.herokuapp.com/) · [Deploy to Heroku from your phone](#deploy-from-your-phone)

</div>

---

```rust,no_run
use paquets::prelude::*;

#[model]
struct Todo {
    id: i64,
    title: String,
    done: bool,
}

fn main() -> std::io::Result<()> {
    let mut app = App::new();

    app.get("/", |_| async {
        Page::new("Home").body(h1().text("Hello 👋"))
    });
    app.api::<Todo>("/api/todos"); // GET, POST, PUT, PATCH, DELETE

    app.run() // http://localhost:3000, or $PORT on Heroku
}
```

That's a complete web app: a server-rendered page with its SEO tags, a REST API stored in a
database, and a security shield in front of every request. Nothing to configure.

## Why Paquets

| | |
|---|---|
| ✨ **Simple** | `use paquets::prelude::*;`, `App::new()`, `app.run()`. Handlers are `async` functions; `?` works on every error and picks the right HTTP status. |
| 🛡️ **Secure by default** | WAF (SQL injection, XSS, RCE, Log4Shell…), rate limiting, CSRF, security headers, request ids, bot blocker. Pages send a Content-Security-Policy that allows exactly their own inline code. |
| 🗄️ **Any database** | [Nuage DB](https://github.com/maxlestage/Nuage) by default in new projects; in memory, SQLite, PostgreSQL, MySQL/MariaDB, Redis, MongoDB, chosen by `NUAGE_URL` or `DATABASE_URL`. `#[model]` gives you typed queries and a REST API in one line. |
| 🔎 **SEO pages** | Pages are finished HTML from the server: title, description, Open Graph, Twitter, canonical, JSON-LD. A built-in theme (light and dark) makes them look good without CSS. |
| 📲 **Installable (PWA)** | `app.pwa(Pwa::new("My app"))`: a web app manifest and an offline service worker, so the app goes on the home screen and keeps working without network. |
| 🏝️ **Islands** | The interactive parts are Rust components compiled to WebAssembly, and only those: the rest of the page ships no code. **Server islands** (`server_island` + `Fragment`) keep a page cacheable while its personal parts load after it, and dialogs and popovers need no code at all. |
| 🎮 **3D** | Active's engines: `paquets::scene` draws scenes with WebGL 2, `paquets::ecs` runs games made of entities, components and systems, in an island's canvas. Every 3D object has a mass, forces, gravity and collisions (`paquets::physics`). |
| ⚡ **Fast** | Built on a server faster than actix-web and axum, a security pipeline of ≈ 6 µs, compile-time SQL. |
| 📱 **Deploy from your phone** | Dockerfile, `heroku.yml`, `app.json` and GitHub Actions are generated: one tap on *Deploy to Heroku*. |

## Four packages, one framework

Paquets assembles four crates, each usable on its own:

| Package | Role | In Paquets |
|---|---|---|
| [**Vitesse**](https://vitesse-f16135654c3d.herokuapp.com/) | HTTP server in the style of Express: routes, middlewares, routers, WebSocket, sessions, HTTPS, HTTP/2 and HTTP/3 | `App` (dereferences to `vitesse::App`), `Request`, `Json`, `Router`… |
| [**Securite**](https://securite-2db4c1994be7.herokuapp.com/) | Security middlewares: WAF, rate limit, CSRF, CORS, headers & CSP, auth… | in front of every request, `app.security(...)` |
| [**memoire-orm**](https://memoire-7f4525f1fdaf.herokuapp.com/) | Type-safe async ORM with compile-time SQL, SQL and NoSQL, relations and full-text search | `#[model]`, `req.db()`, `app.api::<M>()` |
| [**active**](https://active-c1883a966650.herokuapp.com/) | Front end: components, state, server rendering, SEO, WebAssembly islands | `Page`, `div()`, `h1()`, `island(...)`, `use_state` |

## Nuage DB, the default database

Since 0.3.3, projects made by `paquets new` use [Nuage DB](https://github.com/maxlestage/Nuage),
the database of Memoire, written entirely in Rust: a folder of the project while you develop, a
Nuage DB server in production, with the same code.

```rust
let mut app = paquets::App::new();
app.nuage("data"); // data/ while you develop, NUAGE_URL + NUAGE_TOKEN in production
```

- **It looks after itself**: write-ahead log, crash recovery, automatic checkpoints and compaction,
  checksums, and automatic backups to a folder or S3, restored at startup.
- **On disk**, not limited by memory, with **instant copy-on-write branches** for previews and
  tests (`NUAGE_BRANCH`).
- **One server, always on**, with the `/admin` console and the live `/app` dashboard; its client
  also runs in WebAssembly.

Existing projects don't change: without `NUAGE_URL` or `app.nuage(...)`, `DATABASE_URL` still
chooses the database. Guide: [Nuage DB](docs/en/nuage.md).

## Get started

```sh
cargo install --git https://github.com/maxlestage/Paquets paquets --locked    # the `paquets` command
paquets new my-app                # a complete project, ready to deploy
cd my-app
paquets dev                       # http://localhost:3000
```

`paquets new` creates the server (`src/main.rs`: pages, a model and its API), the browser
components (`src/lib.rs`: an island), a `Dockerfile`, Heroku files, and GitHub Actions that test
every push and **merge every green branch into `master` automatically**. `paquets build` makes
the release build, `paquets doctor` checks your tools.

Or add Paquets to an existing project:

```toml
[dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets" }
```

## A tour

```rust
use paquets::prelude::*;

#[model]                         // a table, and JSON in and out
struct Todo {
    id: i64,                     // primary key, generated by the database
    title: String,
    done: bool,
}

/// A page, rendered on the server.
async fn home(req: Request) -> Result<Page> {
    let todos = Todo::query()
        .filter(Todo::DONE.eq(false))
        .order_by(Todo::ID.asc())
        .all(req.db())
        .await?;
    Ok(Page::new("To do")
        .description("What is left to do.")
        .body(h1().text("To do"))
        .body(ul().children(todos.into_iter().map(|t| li().text(t.title)))))
}

/// JSON, with errors that become the right status.
async fn show(req: Request) -> Result<Json<Todo>> {
    let id: i64 = req.param_as("id")?;          // 400 if `id` is not a number
    let todo = Todo::get(req.db(), id).await?; // 404 if there is no such row
    Ok(Json(todo))
}

fn app() -> App {
    let mut app = App::new();
    app.get("/", home);
    app.get("/todos/:id", show);
    app.api::<Todo>("/api/todos");
    app
}

#[tokio::test]
async fn it_works() {
    let client = app().test().await;            // no port, database in memory
    let res = client
        .post("/api/todos")
        .json(&json!({ "title": "Try Paquets", "done": false }))
        .await;
    assert_eq!(res.status(), 201);
    assert!(client.get("/").await.text().contains("Try Paquets"));
}
```

## Documentation

Everything is explained on the [website](https://paquets-90dfc06b6fea.herokuapp.com/en/docs/) and in
[`docs/`](docs/en/README.md), in English, [French](docs/fr/README.md) and [Spanish](docs/es/README.md):

| Getting started | Essentials | Going further | Deploy | Reference |
|---|---|---|---|---|
| [Introduction](docs/en/introduction.md) | [Routing](docs/en/routing.md) | [Islands](docs/en/islands.md) | [Heroku from your phone](docs/en/deploy-heroku-mobile.md) | [Command line](docs/en/cli.md) |
| [Installation](docs/en/installation.md) | [Requests & responses](docs/en/requests-responses.md) | [WebSocket](docs/en/websocket.md) | [Docker](docs/en/deploy-docker.md) | [Cheat sheet](docs/en/cheatsheet.md) |
| [Quick start](docs/en/quick-start.md) | [Pages](docs/en/pages.md) | [Testing](docs/en/testing.md) | [Publish on crates.io](docs/en/publish-crates-io.md) | [The four packages](docs/en/packages.md) |
| [Project structure](docs/en/project-structure.md) | [Database](docs/en/database.md) · [Nuage DB](docs/en/nuage.md) | [Errors](docs/en/errors.md) | [Automation](docs/en/automation.md) | [FAQ](docs/en/faq.md) |
| | [REST API](docs/en/rest-api.md) · [Security](docs/en/security.md) | [Configuration](docs/en/configuration.md) · [Performance](docs/en/performance.md) | | |

API reference: [docs.rs/paquets](https://docs.rs/paquets).

## Deploy from your phone

1. Open `https://heroku.com/deploy?template=https://github.com/maxlestage/Paquets` on your phone,
   choose an app name, tap **Deploy app**. Heroku reads [`app.json`](app.json) and builds, with the
   [emk/rust buildpack](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust) on the
   heroku-26 stack ([`RustConfig`](RustConfig), [`heroku-build.sh`](heroku-build.sh),
   [`Procfile`](Procfile)), the website, which is itself a Paquets app, with its live demo
   (`/demo`, `/api/todos`).
2. Automatic deploys of `master`: in GitHub, *Settings → Secrets and variables → Actions*, add the
   secret `HEROKU_API_KEY` (Heroku → *Account settings* → *API Key*) and the variable
   `HEROKU_APP_NAME`. [`heroku.yml`](.github/workflows/heroku.yml) then deploys every merge.
   With the optional variable `HEROKU_BUILD` set to `docker`, it builds the [`Dockerfile`](Dockerfile)
   instead ([`heroku.yml`](heroku.yml), "container" stack).
3. A database: deploy a [Nuage DB](https://github.com/maxlestage/Nuage) server (its repository
   deploys on Heroku as is) and set the config vars `NUAGE_URL` and `NUAGE_TOKEN`; or Heroku → your
   app → *Resources* → *Heroku Postgres*, whose `DATABASE_URL` is used automatically.

Without GitHub Actions: `heroku create --stack heroku-26 --buildpack emk/rust` (on an existing app,
`heroku stack:set heroku-26` then `heroku buildpacks:set emk/rust`), then `git push heroku master`;
or, in the dashboard, *Settings → Buildpacks → Add buildpack* → `emk/rust` (the stack must not be
"container").

Heroku has no free plan (an Eco dyno costs about $5 a month). Projects created with
`paquets new` deploy the same way, built from their `Dockerfile`. Step-by-step guide:
[docs/en/deploy-heroku-mobile.md](docs/en/deploy-heroku-mobile.md).

## Always merged into master

Every push runs the [CI](.github/workflows/ci.yml): format, clippy (server, browser and every
feature), tests, documentation, MSRV, the projects generated by `paquets new`, the website. When
everything is green, the branch is **merged into `master` automatically** (except branches named
`wip/...`), then the Heroku app, which serves the website, is deployed.

## Publish on crates.io (from your phone)

1. crates.io → *Account Settings* → *API Tokens* → a token with the *publish-new* and
   *publish-update* scopes; add it to GitHub as the secret `CARGO_REGISTRY_TOKEN`.
2. Change `version` in `Cargo.toml` and `macros/Cargo.toml`, write its section in `CHANGELOG.md`,
   push: once CI is green, the version is tagged (`v0.1.1`) and released on its own, nothing to fill in.

[`release.yml`](.github/workflows/release.yml) publishes `paquets-macros`, then `paquets`. crates.io
only accepts dependencies that are on crates.io, so Vitesse, Securite, memoire-orm and Active are
published first, each from its own repository in the same way; the workflow checks it. Guide:
[docs/en/publish-crates-io.md](docs/en/publish-crates-io.md).

## Development

```sh
cargo test --workspace                     # the crate, the CLI, the examples
cargo run --example todo                   # the demo app on http://localhost:3000
cargo run -- new my-app --path .           # the CLI, with this checkout of Paquets
cd site && cargo run                       # the website, itself a Paquets app (see site/README.md)
```

| Folder | Contents |
|---|---|
| [`src/`](src) | the `paquets` crate (`app.rs`, `db.rs`, `api.rs`, `page.rs`, `shield.rs`, `error.rs`) and the CLI (`main.rs`, `cli/`) |
| [`macros/`](macros) | `#[model]` and `#[data]` (`paquets-macros`) |
| [`examples/`](examples) | `hello` and `todo` (the app deployed on Heroku) |
| [`docs/`](docs) | the documentation, in English, French and Spanish |
| [`site/`](site) | the website: a Paquets app (pages rendered by Active, islands in WebAssembly), served by Heroku |

## License

Paquets is proprietary software: © 2026 Maxime Nathan Lestage, all rights
reserved. It is not open source. The source code is published on crates.io
and GitHub so that it can be read, audited and built, and you may use it
freely as a dependency of your own programs, commercial ones included.
Modifying it or redistributing its source needs the author's written
permission. Full terms: [LICENSE](LICENSE).

Contributions (code, documentation, ideas) are welcome and become part of
the project under the same terms: by submitting one, you assign its rights
to the author, as the license states.

## Credits

Designed and developed by Maxime Nathan Lestage,
as part of one family of Rust projects: [Active](https://active-c1883a966650.herokuapp.com/), [Vitesse](https://vitesse-f16135654c3d.herokuapp.com/), [Securite](https://securite-2db4c1994be7.herokuapp.com/), [Memoire](https://memoire-7f4525f1fdaf.herokuapp.com/), [Nuage DB](https://github.com/maxlestage/Nuage) and [Paquets](https://paquets-90dfc06b6fea.herokuapp.com/).
