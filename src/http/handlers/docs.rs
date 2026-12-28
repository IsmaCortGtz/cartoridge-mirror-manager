use laravel::http::header;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::docs;

pub async fn page_index(request: Request) -> laravel::Result<Response> {
    serve_doc_page("index", &request)
}

pub async fn page_show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    serve_doc_page(&slug, &request)
}

pub async fn api_index() -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(json!({ "docs": docs::list_nav()? })))
}

pub async fn api_show(Params(slug): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let doc = docs::load_page(&slug)?.or_abort(404)?;
    let nav = docs::list_nav()?;

    Ok(Json(json!({ "doc": doc, "nav": nav })))
}

fn serve_doc_page(slug: &str, request: &Request) -> laravel::Result<Response> {
    let doc = docs::load_page(slug)?.or_abort(404)?;

    if request.prefers(&["text/html", "text/markdown"]) == Some("text/markdown") {
        return Ok(
            Response::new(doc.markdown).with_header(header::CONTENT_TYPE.as_str(), "text/markdown; charset=utf-8")
        );
    }

    Ok(view("app", ()).into_response())
}
