use laravel::testing::prelude::*;

#[laravel::test]
async fn api_docs_lists_all_guides_with_index_first(app: Application) {
    let res = app.get("/api/docs").await;
    res.assert_ok();

    let body = res.json();
    let docs = body["docs"].as_array().expect("docs array");
    assert_eq!(docs.len(), 6);
    assert_eq!(docs[0]["slug"], "index");
}

#[laravel::test]
async fn api_docs_returns_safe_html_and_toc_headings(app: Application) {
    let res = app.get("/api/docs/getting-started").await;
    res.assert_ok();

    let body = res.json();
    assert_eq!(body["doc"]["slug"], "getting-started");
    let html = body["doc"]["html"].as_str().expect("html string");
    assert!(html.contains("<h2 id=\"prerequisites\">"));
    assert!(!html.contains("<script"));
    assert!(body["doc"]["headings"].as_array().is_some_and(|h| !h.is_empty()));
}

#[laravel::test]
async fn docs_pages_support_browser_html_and_markdown_negotiation(app: Application) {
    app.get("/docs").await.assert_ok().assert_view_is("app");
    app.get("/docs/mirror-protocol").await.assert_ok().assert_view_is("app");

    let md = app.get("/docs/mirror-protocol").header("accept", "text/markdown").await;
    md.assert_ok()
        .assert_header("content-type", "text/markdown; charset=utf-8")
        .assert_see("# Mirror Protocol");
}

#[laravel::test]
async fn unknown_or_traversal_doc_slugs_return_404(app: Application) {
    app.get("/docs/does-not-exist").await.assert_not_found();
    app.get("/api/docs/does-not-exist").await.assert_not_found();
    app.get("/api/docs/..%2FREADME").await.assert_not_found();
}
