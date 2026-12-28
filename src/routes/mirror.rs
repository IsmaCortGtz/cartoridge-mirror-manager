use laravel::prelude::*;

use crate::http::handlers::mirror;

pub fn routes(route: &mut Router) {
    route.prefix("/mirror").group(|route| {
        route.get("/repository.json", mirror::default_index);
        route.get("/packages/{extension_id}/{version_zip}", mirror::default_download);
        route.get("/assets/{extension_id}/cover", mirror::default_cover);
        route.get("/assets/{extension_id}/icon", mirror::default_icon);

        route.get("/{slug}/repository.json", mirror::slug_index);
        route.get("/{slug}/packages/{extension_id}/{version_zip}", mirror::slug_download);
        route.get("/{slug}/assets/{extension_id}/cover", mirror::slug_cover);
        route.get("/{slug}/assets/{extension_id}/icon", mirror::slug_icon);
    });
}
