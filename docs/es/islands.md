# Islas

Una isla es una parte interactiva de una página renderizada en el servidor: un contador, un cuadro de búsqueda, un selector de cantidad. El servidor la renderiza a HTML como el resto de la página. En el navegador, un pequeño bundle de WebAssembly, compilado a partir de la misma función de Rust, hace interactiva solo esa parte. El resto de la página sigue siendo HTML simple y no cuesta nada. Esta página muestra cómo escribir islas, colocarlas en las páginas, compilarlas y desplegarlas.

## Cómo funciona

```text
src/lib.rs ── fn counter(props) ──┬── en el servidor: renderizada a HTML dentro de la página
                                  │
                                  └── paquets build ──▶ pkg/my_app.js + pkg/my_app_bg.wasm
                                                        cargados por el navegador, que hace
                                                        interactivo el contador de la página
```

1. El servidor llama a la función de la isla y escribe su HTML en la página, dentro de un elemento `<active-island>` que guarda su nombre y sus props.
2. Los visitantes ven el contenido de inmediato, incluso antes de que se ejecute ningún script. Los buscadores también lo ven.
3. El navegador carga el bundle, llama a la misma función con las mismas props, se apropia del HTML que ya está ahí (no lo vuelve a dibujar) y conecta los manejadores de eventos.

Solo las páginas que contienen al menos una isla cargan el bundle. Una isla de contador pesa unos **36.8 kB** comprimida, WebAssembly y cargador incluidos: la más pequeña entre los frameworks front-end de Rust.

## Requisitos

Las islas se compilan a WebAssembly, lo que necesita dos herramientas:

- el target `wasm32-unknown-unknown` de Rust;
- `wasm-bindgen-cli`, exactamente en la versión del crate `wasm-bindgen` de tu `Cargo.lock`.

El primer `paquets dev` en un proyecto con islas instala lo que falte (tarda unos minutos, una sola vez). `paquets doctor` muestra lo que está instalado. Consulta [Instalación](installation.md#3-las-herramientas-para-las-islas-opcional).

## Tu primera isla

Un proyecto creado con `paquets new` (sin `--minimal`) ya tiene una isla, `counter`, en `src/lib.rs`. Este es el ciclo completo, con un contador más sencillo.

### 1. Escribe la isla en src/lib.rs

Una isla es una función que recibe sus props como una cadena y devuelve un `Node`:

```rust
// src/lib.rs
use paquets::prelude::*;

/// Un contador: las props son el valor inicial.
pub fn counter(props: &str) -> Node {
    let count = use_state(props.parse::<i32>().unwrap_or(0));
    button()
        .on_click(move |_| count.update(|n| *n += 1))
        .text_dyn(move || format!("Has hecho clic {} veces", count.get()))
        .into()
}
```

- `use_state(initial)` crea un estado: un valor que puede cambiar en el navegador.
- `.on_click(...)` ejecuta código cuando se hace clic en el botón. Aquí suma 1 al estado.
- `.text_dyn(...)` muestra un texto calculado a partir del estado. Cuando el estado cambia, solo se actualiza ese texto en la página.

La isla debe estar en `src/lib.rs` (o en un módulo de la biblioteca), porque el bundle del navegador se compila a partir de la biblioteca.

### 2. Regístrala para el navegador

Al final de `src/lib.rs`, el punto de entrada del navegador enumera todas las islas, por nombre:

```rust
/// El punto de entrada del navegador: hace interactivas todas las islas de la página.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    paquets::hydrate(&[("counter", counter)]);
}
```

`#[wasm_bindgen(start)]` ejecuta `start` en cuanto se carga el bundle. `#[cfg(target_arch = "wasm32")]` deja esta función fuera de la compilación del servidor.

### 3. Colócala en una página

En `src/main.rs`, importa la isla y colócala con `island(name, props, function)`:

```rust
// src/main.rs
use paquets::prelude::*;

use my_app::counter; // `my_app` es el nombre de tu paquete, con `_` en lugar de `-`

async fn home(_req: Request) -> Page {
    Page::new("Inicio")
        .body(h1().text("Un contador"))
        .body(island("counter", "0", counter))
}

fn main() -> std::io::Result<()> {
    let mut app = App::new();
    app.get("/", home);
    app.run()
}
```

El nombre (`"counter"`) debe ser el mismo aquí y en `start()`. Las props (`"0"`) son el valor inicial.

### 4. Ejecútala

```sh
paquets dev
```

`paquets dev` compila `src/lib.rs` a WebAssembly (en modo debug), escribe el bundle en `pkg/` y luego ejecuta el servidor. La línea de arranque muestra el bundle que ha encontrado:

```text
📦 Paquets · http://localhost:3000
   database: memory · security: on (10 guards) · islands: /pkg/my_app.js
```

Abre la página y haz clic en el botón. Después de modificar una isla, vuelve a ejecutar `paquets dev`: `cargo run` por sí solo recompila el servidor, no el bundle.

## Estado, eventos y vistas dinámicas

### Estado

| Método | Úsalo para |
|---|---|
| `use_state(initial)` | crear un estado; el handle es `Copy`, muévelo a tantas closures como necesites |
| `state.get()` | leer una copia del valor |
| `state.with(\|v\| ...)` | leer a través de una referencia, sin copiar (`text.with(String::len)`) |
| `state.set(value)` | reemplazar el valor |
| `state.update(\|v\| ...)` | cambiar el valor in situ (`*n += 1`, `list.push(...)`) |
| `memo(\|\| ...)` | un valor derivado de otros estados, que solo se vuelve a calcular cuando ellos cambian y que solo notifica cuando cambia su resultado (`memo(move \|\| items.with(Vec::len))`) |
| `untrack(\|\| ...)` | leer estados sin seguirlos |
| `on_cleanup(\|\| ...)` | ejecutar código cuando desaparece la parte de la página que lo creó (detener un temporizador, quitar un listener) |

### Eventos

| Método | Evento |
|---|---|
| `.on_click(\|e\| ...)` | un clic |
| `.on_input(\|e\| ...)` | el valor de un campo cambia, con cada pulsación de tecla |
| `.on("keydown", \|e\| ...)` | cualquier evento del DOM, por su nombre: `"change"`, `"submit"`, `"keydown"`, `"focus"`… |

El evento `e` ofrece `e.value()` (el valor del campo), `e.key()` (la tecla de un evento de teclado) y `e.prevent_default()`.

### Vistas dinámicas

Los métodos que reciben una closure en lugar de un valor siguen al estado: la closure se vuelve a ejecutar cuando cambia un estado que lee, y solo se actualiza esa parte de la página.

| Método | Actualiza |
|---|---|
| `.text_dyn(f)` | un texto |
| `.attr_dyn(name, f)` | un atributo (`value` también actualiza un campo) |
| `.class_if(class, f)` | añade una clase mientras `f()` sea `true` |
| `.bool_attr(name, f)` | un atributo booleano: `disabled`, `hidden`, `checked`… |
| `.children_dyn(f)` | una lista de hijos, que se reconstruye cuando cambia |

Un campo de texto que cuenta sus caracteres:

```rust
/// Un campo de texto que cuenta sus caracteres. Las props son el máximo.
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

Colócalo con `island("limited-text", "140", limited_text)` y añade `("limited-text", limited_text)` a la lista de `start()`.

## Props

Las props viajan dentro del HTML de la página, como una cadena. Usa un número o una palabra para los casos sencillos, y JSON para los datos estructurados:

```rust
// src/lib.rs
/// Las props de `add_to_cart`, enviadas como JSON.
#[data]
#[derive(Default)]
pub struct CartProps {
    pub product: String,
    pub price_cents: u32,
}

/// Un campo de cantidad y el precio total.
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
    let props = CartProps { product: "Silla de roble".into(), price_cents: 24900 };
    Page::new("Silla de roble")
        .body(h1().text("Silla de roble"))
        .body(island("add-to-cart", paquets::serde_json::to_string(&props).unwrap(), add_to_cart))
}
```

Las props forman parte del HTML: mantenlas pequeñas y nunca pongas secretos en ellas.

## Las reglas de las islas

- **Todo viene de las props.** Una isla es una función normal (`fn(&str) -> Node`) que no captura nada. En el navegador no tiene acceso a tu base de datos ni al estado de tu servidor: dale lo que necesite a través de sus props. Una vista que depende de algo que solo tiene el servidor (la hora, un número aleatorio, un valor de la base de datos que no se pasa en las props) produce un HTML distinto en el navegador, que el navegador vuelve a dibujar, con un aviso en su consola: `active: re-rendering island (tag mismatch)`.
- **Las islas son independientes.** Cada isla tiene sus propios estados. Si dos partes de una página deben reaccionar la una a la otra (un filtro y una lista), conviértelas en una sola isla, comparte una consulta (consulta [Cargar datos](#cargar-datos-use_query-y-use_mutation)), o comparte un store (consulta [Guardar datos en el navegador](#guardar-datos-en-el-navegador)).
- **El mismo marcado en los dos lados.** Usa `#[cfg(target_arch = "wasm32")]` solo para el comportamiento, nunca para cambiar lo que se renderiza.
- **Los nombres deben coincidir.** Una isla cuyo nombre no está en `start()` se queda estática, sin ningún error.
- **Datos del servidor.** Para leer o enviar datos después de que la página se haya cargado, llama a tu API con el `fetch` del navegador a través de `web-sys` y `wasm-bindgen-futures` (consulta la [guía de eventos de Active](https://active-c1883a966650.herokuapp.com/es/docs/events/)), o usa un formulario HTML normal que envíe los datos a una ruta. Envuelve esas llamadas en `use_query` y `use_mutation` para guardar sus datos en caché y compartirlos (ver más abajo).

## Cargar datos: `use_query` y `use_mutation`

`use_query` carga datos bajo una clave y los comparte con todas las islas de la página que piden la misma clave, como TanStack Query o SWR: una petición, un valor, mostrado en todas partes. Los datos que ya están en caché se muestran al instante y se recargan en segundo plano; `use_mutation` envía un cambio y recarga las consultas afectadas. Ambos están en el prelude; tú escribes la petición en sí (`fetch` a través de `web-sys`, o `gloo-net`):

```rust
use paquets::prelude::*;

async fn load_todos(key: String) -> Result<Vec<String>, String> {
    // GET /api/{key} con web-sys o gloo-net…
    Ok(Vec::new())
}

pub fn todo_count(_props: &str) -> Node {
    // Todas las islas que piden "todos" comparten los mismos datos y la misma petición.
    let todos = use_query(|| "todos".to_string(), load_todos);
    let add = use_mutation(|title: String| async move {
        // POST /api/todos…
        Ok::<_, String>(title)
    })
    .invalidates("todos"); // cuando termina el cambio, recarga "todos", "todos/7"…
    div()
        .child(p().text_dyn(move || match todos.get() {
            None => "Cargando…".to_string(),
            Some(Ok(list)) => format!("{} tarea(s)", list.len()),
            Some(Err(e)) => format!("Error: {e}"),
        }))
        .child(button().on_click(move |_| add.mutate("Nueva".into())).text("Añadir"))
        .into()
}
```

| Método | Para |
|---|---|
| `query.get()` | leer los datos (`None` hasta que llegan por primera vez); una vista que los lee los sigue |
| `query.loading()` / `query.fetching()` | mostrar un marcador mientras no hay nada cargado / un indicador discreto durante una recarga en segundo plano |
| `query.refetch()` | recargar ahora (un botón «Actualizar») |
| `query.set(value)` | reemplazar los datos al instante allí donde se muestran: una actualización optimista, antes de `mutate` |
| `mutation.mutate(input)`, `.pending()`, `.result()` | enviar el cambio, desactivar el botón mientras tanto, leer su resultado |
| `paquets::active::invalidate("todos")` | recargar todas las consultas cuya clave empieza por `todos` |
| `paquets::active::use_query_with(key, QueryOptions::default().stale_time(d), fetch)` | mantener los datos frescos durante `d` en lugar de recargarlos cada vez que una isla los muestra |

Escribe las claves como rutas (`"todos"`, `"todos/7"`, `"users/7/posts"`): así un prefijo nombra una familia. Consulta la [documentación de `use_query`](https://docs.rs/active/latest/active/fn.use_query.html) de Active.

## Guardar datos en el navegador

Con la feature `browser-storage`, las islas pueden guardar datos en el navegador del visitante, con el módulo `web` de Memoire (`paquets::orm::web`):

- **`Store<S>`**, estado de la aplicación al estilo de Pinia: `Store::new("cart")` devuelve el mismo store en todas las islas de la página, guardado en `localStorage` en cada cambio, restaurado en la siguiente visita y sincronizado entre pestañas;
- **`LocalStorageDb`**, una base de datos Memoire en `localStorage`: modelos, consultas y transacciones, como en el servidor.
- **`IndexedDbStorage`** guarda cualquiera de los dos en IndexedDB en lugar de `localStorage`: mucho más espacio y escrituras en segundo plano: `LocalStorageDb::open_with("notas", IndexedDbStorage::open("mi-app").await?)`. Se lee una vez, al abrirlo; un cambio hecho en otra pestaña se ve en la siguiente apertura.

Las islas de `src/lib.rs` se compilan para los dos lados (el servidor las renderiza y luego se hidratan en el navegador), así que activa la feature en las dos dependencias:

```toml
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", features = ["browser-storage"] }

[target.'cfg(target_arch = "wasm32")'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", default-features = false, features = ["client", "browser-storage"] }
```

Dos islas que comparten un carrito, el badge del menú y el botón de la página de un producto:

```rust
use paquets::orm::web::Store;
use paquets::prelude::*;

#[data]
#[derive(Default)]
pub struct Cart {
    pub items: Vec<String>,
}

/// El número de artículos del carrito, al día en todas las islas y todas las pestañas.
pub fn cart_badge(_props: &str) -> Node {
    let count = use_state(0);
    // Los efectos solo se ejecutan en el navegador: el servidor renderiza un carrito vacío.
    effect(move || {
        let cart = Store::<Cart>::new("cart");
        count.set(cart.get(|c| c.items.len()));
        let follow = cart.subscribe_local(move |c| count.set(c.items.len()));
        on_cleanup(move || drop(follow));
    });
    span().class("badge").text_dyn(move || count.get().to_string()).into()
}

/// El botón de la página de un producto. Las props son el nombre del producto.
pub fn add_to_cart(product: &str) -> Node {
    let product = product.to_owned();
    button()
        .text("Añadir al carrito")
        .on_click(move |_| {
            Store::<Cart>::new("cart").update(|c| c.items.push(product.clone()));
        })
        .into()
}
```

Los datos se quedan en el navegador: el servidor nunca los ve, salvo que una isla los envíe (a tu API, con `fetch`). Consulta la [guía de almacenamiento del navegador](https://memoire-7f4525f1fdaf.herokuapp.com/es/docs/browser-storage/) de Memoire para las versiones y las migraciones, `SessionStorage` y `LocalStorageDb`.

## 3D en una isla

Una isla puede dibujar en 3D en un `<canvas>`, con los motores de Active, reexportados por Paquets:

- `paquets::scene`, la escena 3D: mallas, sprites, luces (direccionales, puntuales, focos) con sombras, texturas (imágenes o píxeles, mapas de normales), cámaras, un renderizador WebGL 2, un bucle de animación y `OrbitControls`;
- `paquets::ecs`, el motor de juegos: entidades, componentes y sistemas, una `App` con plugins y horarios, 3D en unidades físicas de luz con texturas, focos y sombras, y 2D (`Camera2d`, `Sprite`, `Mesh2d`).

Cada malla tiene también su física: una masa a partir de su volumen, gravedad, fuerzas y colisiones (`Mass`, `LinearVelocity`, `ExternalForce`, `Restitution`… en la entidad; `paquets::scene::Physics` para una escena; `paquets::physics` por sí solo). La guía de Active lo explica en su parte sobre la física.

Un juego, en una isla:

```rust
// src/game.rs: el juego, en su propio módulo (el preludio del motor de juegos tiene su propio `App`).
use paquets::ecs::prelude::*;

struct Spinning;
paquets::active::component!(Spinning); // un componente, en una línea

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
// src/lib.rs: la isla que lo ejecuta en un canvas.
use paquets::prelude::*;

mod game;

pub fn scene(_props: &str) -> Node {
    canvas().class("scene").use_action(play).into()
}

#[cfg(target_arch = "wasm32")]
fn play(canvas: &paquets::active::Dom) -> impl FnOnce() + use<> {
    let running = game::app().run_in(canvas).ok();
    move || drop(running) // detiene el juego cuando la isla se va
}

#[cfg(not(target_arch = "wasm32"))]
fn play(_canvas: &paquets::active::Dom) -> impl FnOnce() + use<> {
    || {}
}
```

Colócala como cualquier isla: `island("scene", "", scene)`, con un tamaño para el canvas (`.scene { width: 100%; height: 360px; display: block }` en el estilo de la página). El servidor renderiza un canvas vacío; el navegador inicia el juego, que se detiene cuando la isla se va. El juego también funciona sin navegador, en los tests: `app.update()` ejecuta un fotograma, y `RenderFrame::extract` lista lo que la cámara dibujaría. La guía de Active [3D, juegos y física](https://active-c1883a966650.herokuapp.com/es/docs/3d/) presenta sus motores por completo.

## Islas de servidor: partes personales de una página en caché

Una isla de servidor es una parte de la página que el navegador carga **después** de la página,
desde su propia dirección, sin WebAssembly (las server islands de Astro, el partial prerendering
de Next.js). La página es la misma para todos, así que un CDN o el navegador pueden guardarla; lo
que depende del visitante — el carrito, el avatar, «conectado como» — viene de una ruta que
devuelve un `Fragment`:

```rust
use paquets::prelude::*;

app.get("/", |_| async {
    Page::new("Tienda").body(
        div()
            .child(h1().text("Tienda"))
            // Lo que se muestra mientras llega el fragmento (y si falla).
            .child(server_island("/fragments/carrito", p().text("Carrito…"))),
    )
});

app.get("/fragments/carrito", |req: Request| async move {
    let total = 3; // leer la sesión, la base de datos…
    Fragment::new(p().text(format!("{total} artículos en el carrito")))
});
```

- La página recibe un pequeño script de carga (unos 1,4 kB, solo en las páginas con una isla de
  servidor), y su Content-Security-Policy permite exactamente ese script.
- Solo carga direcciones del mismo origen, con las cookies del visitante, y sustituye el hueco
  por el HTML; los scripts de un fragmento nunca se ejecutan. Si hay un error, queda el contenido
  de espera.
- `server_island_with(src, espera, Hydrate::Visible)` espera a que el hueco esté en pantalla
  (`Hydrate::Idle`, `Hydrate::Interaction` y `Hydrate::Media(..)` también funcionan).
- Un `Fragment` no lo guarda ninguna caché por defecto (`Cache-Control: private, no-store`,
  `Vary: Cookie`) y no se indexa solo; `Fragment::new(..).max_age(60)` deja que las cachés
  guarden un fragmento igual para todos.

## Diálogos y popovers sin código

Menús, diálogos y tooltips funcionan solo con HTML, en todos los navegadores actuales (invoker
commands y la API Popover): no hace falta ninguna isla.

```rust
div()
    .child(button().command_for("menu", Command::TogglePopover).text("Menú"))
    .child(nav().id("menu").popover(Popover::Auto).child(a().href("/cuenta").text("Cuenta")))
    .child(button().command_for("confirmar", Command::ShowModal).text("Borrar"))
    .child(
        dialog().id("confirmar")
            .child(p().text("¿Borrar este elemento?"))
            .child(button().command_for("confirmar", Command::Close).text("Cancelar")),
    )
```

El tema integrado da estilo a `dialog` y `[popover]`. Dentro de una isla, `on_command` maneja los
comandos propios (`Command::custom("--refrescar")`).

## Herramientas reactivas recientes

Las islas también tienen las ideas más recientes de los frameworks JavaScript, desde Active:

| | Inspirado en | |
|---|---|---|
| `linked(move \|\| ...)` | `linkedSignal` de Angular, Svelte 5 | un estado calculado a partir de otros que aún se puede cambiar, y que se reinicia cuando cambian sus fuentes |
| `resource.is_pending()`, `latest()` | Solid 2.0 | el valor anterior sigue en pantalla mientras llegan los datos nuevos |
| `optimistic(estado).run(cambio, accion)` | `useOptimistic` de React 19, Solid 2.0 | muestra al instante el resultado esperado, y lo descarta si la acción falla |

## Compilar para producción

```sh
paquets build
```

`paquets build` compila las islas en modo release, con el perfil `wasm-release` optimizado para el tamaño, en `pkg/`, y luego compila el servidor con `cargo build --release`. Despliega `pkg/` (y `public/`) junto al programa: el `Dockerfile` de un proyecto generado ya lo hace (consulta [Docker](deploy-docker.md)).

Al arrancar, la aplicación busca `pkg/<name>.js` y `pkg/<name>_bg.wasm` en la carpeta actual y los sirve en `/pkg/`. Las páginas que contienen islas reciben entonces tres etiquetas en su `<head>`: una precarga del módulo, una precarga del archivo WebAssembly (que se descarga en paralelo con la página) y la línea que lo arranca. Su Content-Security-Policy permite WebAssembly. Las páginas sin islas no reciben nada de esto.

## Configurar un proyecto a mano

Un proyecto creado con `paquets new --minimal`, o un proyecto existente, necesita cuatro cambios para tener islas.

**1. `Cargo.toml`**: un crate, dos targets. La biblioteca también se compila a WebAssembly (`cdylib`), y en el navegador Paquets se usa sin su servidor ni sus bases de datos:

```toml
[lib]
crate-type = ["cdylib", "rlib"]

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets" }

[target.'cfg(target_arch = "wasm32")'.dependencies]
paquets = { git = "https://github.com/maxlestage/Paquets", default-features = false, features = ["client"] }
wasm-bindgen = "0.2"

# El bundle del navegador: lo más pequeño posible.
[profile.wasm-release]
inherits = "release"
opt-level = "s"
lto = true
panic = "abort"
```

Quita `paquets` de la sección `[dependencies]` normal: déjalo solo en las dos secciones de target.

**2. `src/lib.rs`**: las islas y la función `start()` que se mostró antes.

**3. `src/main.rs`**: `use my_app::counter;` e `island(...)` en una página.

**4. `.gitignore`**: añade `/pkg`.

Después, `paquets dev` lo compila todo. Sin la herramienta `paquets`, estos son los comandos que ejecuta:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked   # la versión de Cargo.lock
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/wasm-release/my_app.wasm
cargo run --release
```

El archivo `.wasm` lleva el nombre del paquete, con `-` reemplazado por `_`.

## Solución de problemas

| Problema | Solución |
|---|---|
| La página muestra la isla, pero hacer clic no hace nada | Revisa la línea de arranque: `islands: none` significa que `pkg/` no tiene bundle; ejecuta `paquets dev`. Comprueba que el nombre usado en `island(...)` está en la lista de `start()`. Abre la consola del navegador para ver los errores. |
| `active: re-rendering island (… mismatch)` en la consola | El HTML del servidor y la vista del navegador no coinciden: pasa todos los datos de entrada por las props (consulta las reglas de más arriba). |
| `wasm-bindgen` informa de una diferencia de versión o de esquema | `cargo install wasm-bindgen-cli --version <versión de Cargo.lock> --locked`, o deja que lo haga `paquets dev`. |
| Errores sobre tokio, sockets o `mio` al compilar para wasm32 | Una dependencia exclusiva del servidor se está compilando para el navegador: muévela a `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`. |
| No se encuentra `hydrate` | Falta la feature `client` en la línea de `paquets` para wasm32, o el código no está detrás de `#[cfg(target_arch = "wasm32")]`. |
| Los cambios en una isla no aparecen | Recompila el bundle con `paquets dev` (no solo `cargo run`) y luego recarga la página. |

## Más información

Las islas, los estados y los eventos vienen de [Active](https://active-c1883a966650.herokuapp.com/). Su documentación va más allá: [islas](https://active-c1883a966650.herokuapp.com/es/docs/islands/), [estado y efectos](https://active-c1883a966650.herokuapp.com/es/docs/state/), [eventos](https://active-c1883a966650.herokuapp.com/es/docs/events/) y [aplicaciones del lado del cliente](https://active-c1883a966650.herokuapp.com/es/docs/client-app/) (`paquets::mount_to`, `navigate` y `location` con la feature `client`).

## Próximos pasos

- [Páginas](pages.md): el resto de la página, renderizado en el servidor.
- [Herramienta de línea de comandos](cli.md): `paquets dev` y `paquets build` en detalle.
- [Desplegar con Docker](deploy-docker.md): cómo se compilan las islas en la imagen.
