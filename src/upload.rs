use axum::{
    extract::Multipart,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use rand::Rng;
use std::{env, path::Path};

#[derive(Serialize)]
pub struct Response {
    filename: String,
    message: String,
}

pub async fn upload_file(headers: HeaderMap,mut multipart: Multipart,) -> Result<Json<Response>, (StatusCode, String)> {

    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or((StatusCode::UNAUTHORIZED, "Missing Authorization header".to_string(),))?;

    let expected_token = env::var("TOKEN")
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR,"Server misconfiguration: TOKEN not set".to_string(),))?;

    if auth_header != format!("Bearer {}", expected_token) {
        return Err(( StatusCode::UNAUTHORIZED, "Invalid token".to_string(),));
    }

    let mut r_file_name: Option<String> = None;

    while let Some(mut field) = multipart.next_field().await.map_err(|_| (StatusCode::BAD_REQUEST, "Invalid multipart body".to_string(),))? {
        let file_name = field.file_name()
            .ok_or((StatusCode::BAD_REQUEST, "Missing filename".to_string(),))?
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
            .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR,"Failed to create file".to_string(),))?;

        while let Some(chunk) = field.chunk().await.map_err(|_|(StatusCode::BAD_REQUEST, "Failed to read upload chunk".to_string(),))? {
            file.write_all(&chunk)
                .await
                .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR,"Failed to write file".to_string(),))?
        }

        r_file_name = Some(new_file_name);
    }

    let file_name = r_file_name.ok_or((StatusCode::BAD_REQUEST,"No file provided".to_string(),))?;

    Ok(Json(Response {
        filename: file_name,
        message: "File uploaded successfully.".to_string(),
    }))
}
