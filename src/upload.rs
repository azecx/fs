use axum::{
    extract::Multipart,
    http::StatusCode,
};

use tokio::io::AsyncWriteExt;

pub async fn upload_file(mut multipart: Multipart) -> Result<&'static str, StatusCode> {
    while let Some(mut field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
        let file_name = field.file_name()
            .ok_or(StatusCode::BAD_REQUEST)?
            .to_string();

        //create the filee
        let mut file = tokio::fs::File::create(format!("./files/{}", file_name))
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        while let Some(chunk) = field.chunk().await.map_err(|_| StatusCode::BAD_REQUEST)? {
            file.write_all(&chunk)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        }
    }

    Ok("File uploaded successfully")
}