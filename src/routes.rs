use actix_web::web;
use crate::handlers::{generate_plan, download_ics};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/generate-plan").route(web::post().to(generate_plan))
    )
    .service(
        web::resource("/download.ics").route(web::get().to(download_ics))
    );
}
