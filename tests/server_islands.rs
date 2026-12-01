//! Server islands: the page is the same for everyone, the personal parts come after, from
//! their own address, and the page's policy allows exactly their loader.

use paquets::prelude::*;

fn sha256_of_script(js: &str) -> String {
    paquets::securite::headers::ContentSecurityPolicy::hashes_for_inline_scripts(&format!(
        "<script>{js}</script>"
    ))
    .pop()
    .unwrap()
}

fn app() -> App {
    let mut app = App::new();
    app.database("memory");
    app.get("/shop", |_| async {
        Page::new("Shop").body(
            div()
                .child(h1().text("Shop"))
                .child(server_island("/fragments/cart", p().text("Cart…"))),
        )
    });
    app.get("/plain", |_| async {
        Page::new("Plain").body(h1().text("Plain"))
    });
    app.get("/fragments/cart", |_| async {
        Fragment::new(p().class("cart").text("3 items"))
    });
    app.get("/fragments/news", |_| async {
        Fragment::new(p().text("News")).max_age(60)
    });
    app
}

#[tokio::test]
async fn the_page_loads_its_server_islands_under_its_own_policy() {
    let client = app().test().await;
    let res = client.get("/shop").await;
    assert_eq!(res.status(), 200);
    let html = res.text();
    assert!(
        html.contains(r#"<active-server-island data-src="/fragments/cart">"#),
        "{html}"
    );
    assert!(html.contains("<p>Cart…</p>"));
    let loader = active::server_island_script();
    assert!(html.contains(&format!("<script>{loader}</script>")));
    let csp = res.header("content-security-policy").unwrap();
    assert!(csp.contains(&sha256_of_script(loader)), "{csp}");
    // Not on a page without server islands.
    let plain = client.get("/plain").await;
    assert!(!plain.text().contains(loader));
    assert!(
        !plain
            .header("content-security-policy")
            .unwrap()
            .contains(&sha256_of_script(loader))
    );
}

#[tokio::test]
async fn fragments_are_html_kept_by_nobody_by_default() {
    let client = app().test().await;
    let res = client.get("/fragments/cart").await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.text(), r#"<p class="cart">3 items</p>"#);
    assert!(res.header("content-type").unwrap().starts_with("text/html"));
    assert_eq!(res.header("cache-control"), Some("private, no-store"));
    assert_eq!(res.header("vary"), Some("Cookie"));
    assert_eq!(res.header("x-robots-tag"), Some("noindex"));
    let shared = client.get("/fragments/news").await;
    assert_eq!(shared.header("cache-control"), Some("public, max-age=60"));
}

#[tokio::test]
async fn dialogs_and_popovers_need_no_script() {
    let html = Page::new("Menu")
        .body(
            div()
                .child(
                    button()
                        .command_for("menu", Command::TogglePopover)
                        .text("Menu"),
                )
                .child(div().id("menu").popover(Popover::Auto).text("Hello"))
                .child(button().command_for("ask", Command::ShowModal).text("Ask"))
                .child(
                    dialog()
                        .id("ask")
                        .child(button().command_for("ask", Command::Close).text("OK")),
                ),
        )
        .render();
    assert!(
        html.contains(r#"commandfor="menu" command="toggle-popover""#),
        "{html}"
    );
    assert!(html.contains(r#"popover="auto""#));
    assert!(html.contains(r#"command="show-modal""#) && html.contains(r#"command="close""#));
    assert!(!html.contains("<script"));
}
