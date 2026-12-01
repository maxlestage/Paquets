# Islands

An island is an interactive part of a server-rendered page: a counter, a search box, a quantity selector. The server renders it to HTML like the rest of the page. In the browser, a small WebAssembly bundle, compiled from the same Rust function, makes only that part interactive. The rest of the page stays plain HTML and costs nothing. This page shows how to write islands, place them in pages, build them and deploy them.

## How it works

```text
src/lib.rs ── fn counter(props) ──┬── on the server: rendered to HTML inside the page
                                  │
                                  └── paquets build ──▶ pkg/my_app.js + pkg/my_app_bg.wasm
                                                        loaded by the browser, which makes
                                                        the counter on the page interactive
```

1. The server calls the island's function and writes its HTML into the page, inside an `<active-island>` element that records its name and props.
2. Visitors see the content immediately, even before any script runs. Search engines see it too.
3. The browser loads the bundle, calls the same function with the same props, takes over the HTML that is already there (it doesn't redraw it) and attaches the event handlers.

Only pages that contain at least one island load the bundle. A counter island weighs about **36.8 kB** compressed, WebAssembly and loader included, the smallest among Rust front-end frameworks.

## Requirements

Islands are compiled to WebAssembly, which needs two tools:

- the `wasm32-unknown-unknown` target of Rust;
- `wasm-bindgen-cli`, at exactly the version of the `wasm-bindgen` crate in your `Cargo.lock`.

The first `paquets dev` in a project with islands installs whatever is missing (it takes a few minutes, once). `paquets doctor` shows what is installed. See [Installation](installation.md#3-the-tools-for-islands-optional).

## Your first island

A project created with `paquets new` (without `--minimal`) already has an island, `counter`, in `src/lib.rs`. Here is the whole cycle, with a simpler counter.

### 1. Write the island in src/lib.rs

An island is a function that takes its props as a string and returns a `Node`:

```rust
// src/lib.rs
use paquets::prelude::*;

/// A counter: the props are the starting value.
pub fn counter(props: &str) -> Node {
    let count = use_state(props.parse::<i32>().unwrap_or(0));
    button()
        .on_click(move |_| count.update(|n| *n += 1))
        .text_dyn(move || format!("Clicked {} times", count.get()))
        .into()
}
```

- `use_state(initial)` creates a state: a value that can change in the browser.
- `.on_click(...)` runs code when the button is clicked. Here it adds 1 to the state.
- `.text_dyn(...)` shows a text computed from the state. When the state changes, only that text is updated in the page.

The island must live in `src/lib.rs` (or a module of the library), because the browser bundle is built from the library.

### 2. Register it for the browser

At the end of `src/lib.rs`, the browser entry point lists every island, by name:

```rust
/// The browser entry point: makes every island of the page interactive.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    paquets::hydrate(&[("counter", counter)]);
}
```

`#[wasm_bindgen(start)]` runs `start` as soon as the bundle is loaded. `#[cfg(target_arch = "wasm32")]` keeps this function out of the server build.

### 3. Place it in a page

In `src/main.rs`, import the island and place it with `island(name, props, function)`:

```rust
// src/main.rs
use paquets::prelude::*;

use my_app::counter; // `my_app` is your package name, with `_` instead of `-`

async fn home(_req: Request) -> Page {
    Page::new("Home")
        .body(h1().text("A counter"))
        .body(island("counter", "0", counter))
}

fn main() -> std::io::Result<()> {
    let mut app = App::new();
    app.get("/", home);
    app.run()
}
```

The name (`"counter"`) must be the same here and in `start()`. The props (`"0"`) are the starting value.

### 4. Run it

```sh
paquets dev
```

`paquets dev` compiles `src/lib.rs` to WebAssembly (in debug mode), writes the bundle to `pkg/`, then runs the server. The startup line shows the bundle it found:

```text
📦 Paquets · http://localhost:3000
   database: memory · security: on (10 guards) · islands: /pkg/my_app.js
```

Open the page and click the button. After changing an island, run `paquets dev` again: `cargo run` alone rebuilds the server, not the bundle.

## State, events and dynamic views

### State

| Method | Use it to |
|---|---|
| `use_state(initial)` | create a state; the handle is `Copy`, move it into as many closures as you need |
| `state.get()` | read a copy of the value |
| `state.with(\|v\| ...)` | read through a reference, without copying (`text.with(String::len)`) |
| `state.set(value)` | replace the value |
| `state.update(\|v\| ...)` | change the value in place (`*n += 1`, `list.push(...)`) |
| `memo(\|\| ...)` | a value derived from other states, computed again only when they change, and that notifies only when its result changes (`memo(move \|\| items.with(Vec::len))`) |
| `untrack(\|\| ...)` | read states without following them |
| `on_cleanup(\|\| ...)` | run code when the part of the page that created it goes away (stop a timer, remove a listener) |

### Events

| Method | Event |
|---|---|
| `.on_click(\|e\| ...)` | a click |
| `.on_input(\|e\| ...)` | the value of a field changes, at each keystroke |
| `.on("keydown", \|e\| ...)` | any DOM event, by name: `"change"`, `"submit"`, `"keydown"`, `"focus"`… |

The event `e` gives `e.value()` (the value of the field), `e.key()` (the key of a keyboard event) and `e.prevent_default()`.

### Dynamic views

Methods that take a closure instead of a value follow the state: the closure runs again when a state it reads changes, and only that part of the page is updated.

| Method | Updates |
|---|---|
| `.text_dyn(f)` | a text |
| `.attr_dyn(name, f)` | an attribute (`value` also updates a field) |
| `.class_if(class, f)` | adds a class while `f()` is `true` |
| `.bool_attr(name, f)` | a boolean attribute: `disabled`, `hidden`, `checked`… |
| `.children_dyn(f)` | a list of children, rebuilt when it changes |

A text field that counts its characters:

```rust
/// A text field that counts its characters. The props are the maximum.
pub fn limited_text(props: &str) -> Node {
    let max: usize = props.parse().unwrap_or(280);
    let text = use_state(String::new());
    let count = move || text.with(|t| t.chars().count());
    div()
        .child(textarea().attr("name", "message").on_input(move |e| text.set(e.value())))
        .child(
            p().class("muted")
                .class_if("too-long", move || count() > max)
                .text_dyn(move || format!("{} / {max}", count())),
        )
        .into()
}
```

Place it with `island("limited-text", "140", limited_text)` and add `("limited-text", limited_text)` to the list in `start()`.

## Props

Props travel inside the page's HTML, as a string. Use a number or a word for simple cases, and JSON for structured data:

```rust
// src/lib.rs
/// The props of `add_to_cart`, sent as JSON.
#[data]
#[derive(Default)]
pub struct CartProps {
    pub product: String,
    pub price_cents: u32,
}

/// A quantity field and the total price.
pub fn add_to_cart(props: &str) -> Node {
    let props: CartProps = paquets::serde_json::from_str(props).unwrap_or_default();
    let price = props.price_cents;
    let quantity = use_state(1u32);
    div()
        .class("row")
        .child(strong().text(props.product))
        .child(
            input()
                .attr("type", "number")
                .attr("min", "1")
                .attr_dyn("value", move || quantity.get().to_string())
                .on_input(move |e| quantity.set(e.value().parse().unwrap_or(1))),
        )
        .child(span().text_dyn(move || {
            let total = quantity.get() * price;
            format!("{}.{:02} €", total / 100, total % 100)
        }))
        .into()
}
```

```rust
// src/main.rs
use my_app::{CartProps, add_to_cart};

async fn product(_req: Request) -> Page {
    let props = CartProps { product: "Oak chair".into(), price_cents: 24900 };
    Page::new("Oak chair")
        .body(h1().text("Oak chair"))
        .body(island("add-to-cart", paquets::serde_json::to_string(&props).unwrap(), add_to_cart))
}
```

Props are part of the HTML: keep them small, and never put secrets in them.

## The rules of islands

- **Everything comes from the props.** An island is a plain function (`fn(&str) -> Node`) that captures nothing. In the browser it has no access to your database or your server state: give it what it needs through its props. A view that depends on something only the server has (the time, a random number, a database value not passed in the props) produces a different HTML in the browser, which the browser then redraws, with a warning in its console: `active: re-rendering island (tag mismatch)`.
- **Islands are independent.** Each island has its own states. If two parts of a page must react to each other (a filter and a list), make them one island, share a query (see [Loading data](#loading-data-use_query-and-use_mutation)), or share a store (see [Keeping data in the browser](#keeping-data-in-the-browser)).
- **The same markup on both sides.** Use `#[cfg(target_arch = "wasm32")]` only for behaviour, never to change what is rendered.
- **Names must match.** An island whose name is not in `start()` simply stays static, without any error.
- **Data from the server.** To read or send data after the page has loaded, call your API with the browser's `fetch` through `web-sys` and `wasm-bindgen-futures` (see [Active's events guide](https://active-c1883a966650.herokuapp.com/en/docs/events/)), or use a plain HTML form that posts to a route. Wrap those calls in `use_query` and `use_mutation` to cache and share their data (see below).

## Loading data: `use_query` and `use_mutation`

`use_query` loads data under a key and shares it with every island of the page that asks for the same key, like TanStack Query or SWR: one request, one value, shown everywhere. Data already in the cache is shown at once and reloaded in the background; `use_mutation` sends a change and reloads the queries it affects. Both are in the prelude; you write the request itself (`fetch` through `web-sys`, or `gloo-net`):

```rust
use paquets::prelude::*;

async fn load_todos(key: String) -> Result<Vec<String>, String> {
    // GET /api/{key} with web-sys or gloo-net…
    Ok(Vec::new())
}

pub fn todo_count(_props: &str) -> Node {
    // Every island asking for "todos" shares the same data and the same request.
    let todos = use_query(|| "todos".to_string(), load_todos);
    let add = use_mutation(|title: String| async move {
        // POST /api/todos…
        Ok::<_, String>(title)
    })
    .invalidates("todos"); // once the change is done, reloads "todos", "todos/7"…
    div()
        .child(p().text_dyn(move || match todos.get() {
            None => "Loading…".to_string(),
            Some(Ok(list)) => format!("{} todo(s)", list.len()),
            Some(Err(e)) => format!("Error: {e}"),
        }))
        .child(button().on_click(move |_| add.mutate("New".into())).text("Add"))
        .into()
}
```

| Method | Use it to |
|---|---|
| `query.get()` | read the data (`None` until it first arrives); a view that reads it follows it |
| `query.loading()` / `query.fetching()` | show a placeholder while nothing is loaded yet / a discreet indicator during a background reload |
| `query.refetch()` | reload now (a "Refresh" button) |
| `query.set(value)` | replace the data at once everywhere it is shown: an optimistic update, before `mutate` |
| `mutation.mutate(input)`, `.pending()`, `.result()` | send the change, disable the button while it runs, read its output |
| `paquets::active::invalidate("todos")` | reload every query whose key starts with `todos` |
| `paquets::active::use_query_with(key, QueryOptions::default().stale_time(d), fetch)` | keep the data fresh for `d` instead of reloading it each time an island shows it |

Write keys like paths (`"todos"`, `"todos/7"`, `"users/7/posts"`) so that a prefix names a family. See Active's [`use_query` documentation](https://docs.rs/active/latest/active/fn.use_query.html).

## Keeping data in the browser

With the `browser-storage` feature, islands can keep data in the visitor's browser, with the `web` module of Memoire (`paquets::orm::web`):

- **`Store<S>`**, application state in the spirit of Pinia: `Store::new("cart")` returns the same store in every island of the page, saved in `localStorage` at every change, restored on the next visit and kept in step across tabs;
- **`LocalStorageDb`**, a Memoire database in `localStorage`: models, queries and transactions, as on the server.
- **`IndexedDbStorage`** keeps either of them in IndexedDB instead of `localStorage` — far more room, writes in the background: `LocalStorageDb::open_with("notes", IndexedDbStorage::open("my-app").await?)`. It is read once when opened; a change made in another tab is seen at the next opening.

The islands of `src/lib.rs` are compiled for both sides (rendered by the server, then hydrated in the browser), so turn the feature on in both dependencies:

```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", features = ["browser-storage"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", default-features = false, features = ["client", "browser-storage"] }
```

Two islands sharing a cart, the badge of the menu and the button of a product page:

```rust
use paquets::orm::web::Store;
use paquets::prelude::*;

#[data]
#[derive(Default)]
pub struct Cart {
    pub items: Vec<String>,
}

/// The number of articles in the cart, kept up to date in every island and tab.
pub fn cart_badge(_props: &str) -> Node {
    let count = use_state(0);
    // Effects only run in the browser: the server renders an empty cart.
    effect(move || {
        let cart = Store::<Cart>::new("cart");
        count.set(cart.get(|c| c.items.len()));
        let follow = cart.subscribe_local(move |c| count.set(c.items.len()));
        on_cleanup(move || drop(follow));
    });
    span().class("badge").text_dyn(move || count.get().to_string()).into()
}

/// The button of a product page. The props are the product's name.
pub fn add_to_cart(product: &str) -> Node {
    let product = product.to_owned();
    button()
        .text("Add to cart")
        .on_click(move |_| {
            Store::<Cart>::new("cart").update(|c| c.items.push(product.clone()));
        })
        .into()
}
```

The data stays in the browser: the server never sees it unless an island sends it (to your API, with `fetch`). See Memoire's [browser storage guide](https://memoire-7f4525f1fdaf.herokuapp.com/en/docs/browser-storage/) for versions and migrations, `SessionStorage` and `LocalStorageDb`.

## 3D in an island

An island can draw 3D in a `<canvas>`, with Active's engines, re-exported by Paquets:

- `paquets::scene`, the 3D scene: meshes, sprites, lights (directional, point, spot) with shadows, textures (images or pixels, normal maps), cameras, a WebGL 2 renderer, an animation loop and `OrbitControls`;
- `paquets::ecs`, the game engine: entities, components and systems, an `App` with plugins and schedules, 3D in physical light units with textures, spots and shadows, and 2D (`Camera2d`, `Sprite`, `Mesh2d`).

Every mesh also has physics: a mass from its volume, gravity, forces and collisions (`Mass`, `LinearVelocity`, `ExternalForce`, `Restitution`… on the entity; `paquets::scene::Physics` for a scene; `paquets::physics` on its own). Active's guide explains it in its physics section.

A game, in an island:

```rust
// src/game.rs: the game, in its own module (the game engine's prelude has its own `App`).
use paquets::ecs::prelude::*;

struct Spinning;
paquets::active::component!(Spinning); // a component, in one line

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Spinning,
    ));
    commands.spawn((PointLight::default(), Transform::from_xyz(4.0, 8.0, 4.0)));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 2.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn spin(time: Res<Time>, mut cubes: Query<&mut Transform, With<Spinning>>) {
    for mut transform in &mut cubes {
        transform.rotate_y(time.delta_secs());
    }
}

pub fn app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins).add_systems(Startup, setup).add_systems(Update, spin);
    app
}
```

```rust
// src/lib.rs: the island that runs it in a canvas.
use paquets::prelude::*;

mod game;

pub fn scene(_props: &str) -> Node {
    canvas().class("scene").use_action(play).into()
}

#[cfg(target_arch = "wasm32")]
fn play(canvas: &paquets::active::Dom) -> impl FnOnce() + use<> {
    let running = game::app().run_in(canvas).ok();
    move || drop(running) // stops the game when the island goes
}

#[cfg(not(target_arch = "wasm32"))]
fn play(_canvas: &paquets::active::Dom) -> impl FnOnce() + use<> {
    || {}
}
```

Place it like any island: `island("scene", "", scene)`, with a size for the canvas (`.scene { width: 100%; height: 360px; display: block }` in the page's style). The server renders an empty canvas; the browser starts the game, which stops when the island goes. The game also runs without a browser, in tests: `app.update()` runs one frame, and `RenderFrame::extract` lists what the camera would draw. Active's guide [3D, games and physics](https://active-c1883a966650.herokuapp.com/en/docs/3d/) shows its engines in full.

## Server islands: personal parts of a cached page

A server island is a part of the page that the browser loads **after** the page, from its own
address, with no WebAssembly (Astro's server islands, Next.js's partial prerendering). The page
stays the same for everyone, so a CDN or the browser can keep it; what depends on the visitor —
the cart, the avatar, "logged in as" — comes from a route that returns a `Fragment`:

```rust
use paquets::prelude::*;

app.get("/", |_| async {
    Page::new("Shop").body(
        div()
            .child(h1().text("Shop"))
            // What is shown until the fragment arrives (and if it fails).
            .child(server_island("/fragments/cart", p().text("Cart…"))),
    )
});

app.get("/fragments/cart", |req: Request| async move {
    let count = 3; // read the session, the database…
    Fragment::new(p().text(format!("{count} items in the cart")))
});
```

- The page gets a small loader script (about 1.4 kB, only on pages with a server island), and its
  Content-Security-Policy allows exactly that script.
- The loader fetches same-origin addresses only, with the visitor's cookies, and replaces the
  placeholder with the HTML; scripts inside a fragment never run. On an error, the fallback stays.
- `server_island_with(src, fallback, Hydrate::Visible)` waits until the placeholder is on screen
  (`Hydrate::Idle`, `Hydrate::Interaction` and `Hydrate::Media(..)` work too).
- A `Fragment` is never kept by caches by default (`Cache-Control: private, no-store`,
  `Vary: Cookie`) and is not indexed on its own; `Fragment::new(..).max_age(60)` lets caches keep
  a fragment that is the same for everyone.

## Dialogs and popovers without code

Menus, dialogs and tooltips work with HTML alone, in every current browser (invoker commands and
the Popover API): no island needed.

```rust
div()
    .child(button().command_for("menu", Command::TogglePopover).text("Menu"))
    .child(nav().id("menu").popover(Popover::Auto).child(a().href("/account").text("Account")))
    .child(button().command_for("confirm", Command::ShowModal).text("Delete"))
    .child(
        dialog().id("confirm")
            .child(p().text("Delete this item?"))
            .child(button().command_for("confirm", Command::Close).text("Cancel")),
    )
```

The built-in theme styles `dialog` and `[popover]`. Inside an island, `on_command` handles custom
commands (`Command::custom("--refresh")`).

## Newer reactive tools

Islands also have the newest ideas of JavaScript frameworks, from Active:

| | Inspired by | |
|---|---|---|
| `linked(move \|\| ...)` | Angular `linkedSignal`, Svelte 5 | a state computed from others that you can still change, reset when its sources change |
| `resource.is_pending()`, `latest()` | Solid 2.0 | the previous value stays on screen while new data loads |
| `optimistic(state).run(change, action)` | React 19 `useOptimistic`, Solid 2.0 | shows the expected result at once, and drops it if the action fails |

## Building for production

```sh
paquets build
```

`paquets build` compiles the islands in release mode, with the size-optimised `wasm-release` profile, into `pkg/`, then builds the server with `cargo build --release`. Deploy `pkg/` (and `public/`) next to the program: the `Dockerfile` of a generated project already does it (see [Docker](deploy-docker.md)).

At startup, the app looks for `pkg/<name>.js` and `pkg/<name>_bg.wasm` in the current folder and serves them at `/pkg/`. Pages that contain islands then get three tags in their `<head>`: a preload of the module, a preload of the WebAssembly file (downloaded in parallel with the page), and the line that starts it. Their Content-Security-Policy allows WebAssembly. Pages without islands get none of this.

## Setting up a project by hand

A project created with `paquets new --minimal`, or an existing project, needs four changes to get islands.

**1. `Cargo.toml`**: one crate, two targets. The library is also compiled to WebAssembly (`cdylib`), and Paquets is used without its server and databases in the browser:

```toml
[lib]
crate-type = ["cdylib", "rlib"]

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", default-features = false, features = ["client"] }
wasm-bindgen = "0.2"

# The browser bundle: as small as possible.
[profile.wasm-release]
inherits = "release"
opt-level = "s"
lto = true
panic = "abort"
```

Remove `paquets` from the plain `[dependencies]` section: keep it only in the two target sections.

**2. `src/lib.rs`**: the islands and the `start()` function shown above.

**3. `src/main.rs`**: `use my_app::counter;` and `island(...)` in a page.

**4. `.gitignore`**: add `/pkg`.

Then `paquets dev` builds everything. Without the `paquets` tool, these are the commands it runs:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # the version of Cargo.lock
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/wasm-release/my_app.wasm
cargo run --release
```

The `.wasm` file is named after the package, with `-` replaced by `_`.

## Troubleshooting

| Problem | Solution |
|---|---|
| The page shows the island, but clicking does nothing | Check the startup line: `islands: none` means `pkg/` has no bundle; run `paquets dev`. Check that the name in `island(...)` is in the list of `start()`. Open the browser's console for errors. |
| `active: re-rendering island (… mismatch)` in the console | The server HTML and the browser view differ: pass every input through the props (see the rules above). |
| `wasm-bindgen` reports a version or schema mismatch | `cargo install wasm-bindgen-cli --version <version in Cargo.lock> --locked`, or let `paquets dev` do it. |
| Errors about tokio, sockets or `mio` when building for wasm32 | A server-only dependency is compiled for the browser: move it under `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`. |
| `hydrate` not found | The `client` feature is missing on the wasm32 `paquets` line, or the code is not behind `#[cfg(target_arch = "wasm32")]`. |
| Changes to an island don't show up | Rebuild the bundle with `paquets dev` (not just `cargo run`), then reload the page. |

## Learn more

Islands, states and events come from [Active](https://active-c1883a966650.herokuapp.com/). Its documentation goes further: [islands](https://active-c1883a966650.herokuapp.com/en/docs/islands/), [state and effects](https://active-c1883a966650.herokuapp.com/en/docs/state/), [events](https://active-c1883a966650.herokuapp.com/en/docs/events/), and [client-side apps](https://active-c1883a966650.herokuapp.com/en/docs/client-app/) (`paquets::mount_to`, `navigate` and `location` with the `client` feature).

## Next steps

- [Pages](pages.md): the rest of the page, rendered on the server.
- [Command line tool](cli.md): `paquets dev` and `paquets build` in detail.
- [Deploy with Docker](deploy-docker.md): how islands are built in the image.
