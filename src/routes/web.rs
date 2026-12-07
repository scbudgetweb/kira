use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    appearance, browse, doc_exports, home, issue_positions, issues, logo, page_images, page_positions, projects,
    settings, status_positions,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    resource!(projects);
    resource!(projects::statuses::{store, update, destroy}).shallow();
    resource!(projects::issues).shallow();
    resource!(issues::comments::{store, update, destroy}).shallow();
    resource!(issues::attachments::{store, show, destroy}).shallow();
    resource!(projects::pages).shallow();
    resource!(projects::labels::{destroy}).shallow();
    route.patch("/statuses/{status}/position", status_positions::update);
    route.patch("/issues/{issue}/position", issue_positions::update);
    route.patch("/pages/{page}/position", page_positions::update);
    route.post("/projects/{project}/page-images", page_images::store);
    route.get("/projects/{project}/docs/export", doc_exports::show);
    route.get("/browse/{key}", browse::show);

    resource!(settings::{show, update}).single();
    route.prefix("/settings").group(|route| {
        resource!(logo::{store, destroy}).single();
        resource!(appearance::{update}).single();
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
