use axum::{
    extract::Multipart,
    http::StatusCode,
    response::Json,
};
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use rand::{Rng, distr::{Alphabetic, Alphanumeric}};
use std::path::Path;

#[derive(Serialize)]
pub struct Response {
    filename: String,
    message: String,
}

pub async fn upload_file(mut multipart: Multipart) -> Result<Json<Response>, StatusCode> {
    let mut r_file_name: Option<String> = None;

    while let Some(mut field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        let file_name = field.file_name()
            .ok_or(StatusCode::BAD_REQUEST)?
            .to_string();

        let extension = Path::new(&file_name)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        let random: String = (0..5)
            .map(|_| {
                let c = rand::rng().random_range(b'a'..=b'z') as char;
                c
            })
            .collect();

        let new_file_name = if extension.is_empty() {
            random
        } else {
            format!("{}.{}", random, extension)
        };

        // create the file
        let mut file = tokio::fs::File::create(format!("./files/{}", &new_file_name))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        while let Some(chunk) = field.chunk().await.map_err(|_| StatusCode::BAD_REQUEST)? {
            file.write_all(&chunk)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }

        r_file_name = Some(new_file_name);
    }

    let file_name = r_file_name.ok_or(StatusCode::BAD_REQUEST)?;

    Ok(Json(Response {
        filename: file_name,
        message: "File uploaded successfully.".to_string(),
    }))
}
