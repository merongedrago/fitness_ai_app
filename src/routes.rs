use actix_web::web;
use crate::handlers::generate_plan;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/generate-plan").route(web::post().to(generate_plan))
    );
}
