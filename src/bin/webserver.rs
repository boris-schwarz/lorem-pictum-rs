use std::io::Cursor;

use axum::{
    Router,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use image::{ImageError, Rgb};
use lorem_pictum_rs::{Pictum, rgb_from_user_input};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new().route("/", get(root));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
async fn root() -> Response {
    // doesn't work, need either a builder for Pictum or some sort of default values
    get_image(800, 600, "cfcfcf", "800x600", "ffffff")
}

async fn get_image(
    w: Some<u32>,
    h: Some<u32>,
    bg: Some<String>,
    text: Some<String>,
    color: Some<String>,
) -> Response {
    let w: u32 = 800;
    let h: u32 = 600;

    let bg_input: String = "#008d65".to_owned();
    let color_input: String = "ffffff".to_owned();

    let bg: Rgb<u8> = rgb_from_user_input(bg_input);
    let color: Rgb<u8> = rgb_from_user_input(color_input);

    let mut pic: Pictum = Pictum::new(w, h);
    pic.add_background(bg);
    pic.add_text(format!("{}x{}", w, h).as_str(), color);

    let result: Result<Vec<u8>, ImageError> = pic.into_bytes();
    match result {
        Ok(bytes) => (StatusCode::OK, [(header::CONTENT_TYPE, "image/png")], bytes).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
