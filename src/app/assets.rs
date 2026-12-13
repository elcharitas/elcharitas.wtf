use axum::{http::header, response::IntoResponse};

pub async fn font_handler(
    axum::extract::Path(name): axum::extract::Path<String>,
) -> axum::response::Response {
    let font: &[u8] = match name.as_str() {
        "anton.woff2" => include_bytes!("../../public/fonts/anton.woff2"),
        "openmono-kinky-400.woff2" => include_bytes!("../../public/fonts/openmono-kinky-400.woff2"),
        "openmono-brand-700.woff2" => include_bytes!("../../public/fonts/openmono-brand-700.woff2"),
        "openmono-cond-500.woff2" => include_bytes!("../../public/fonts/openmono-cond-500.woff2"),
        _ => return axum::http::StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, "font/woff2"),
            (header::CACHE_CONTROL, "public, max-age=31536000"),
        ],
        font,
    )
        .into_response()
}

pub async fn styles_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../public/styles.css"),
    )
}

pub async fn syntax_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../public/syntax.js"),
    )
}

pub async fn favicon_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/png")],
        include_bytes!("../../public/icon.png").as_slice(),
    )
}

pub async fn og_image_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/png")],
        include_bytes!("../../public/og.png").as_slice(),
    )
}
