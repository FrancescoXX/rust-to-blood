use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftNote {
    pub text: String,
}

type SharedNotes = Arc<Mutex<Vec<Note>>>;

async fn list_notes(State(store): State<SharedNotes>) -> Json<Vec<Note>> {
    Json(store.lock().unwrap().clone())
}

async fn get_note(
    State(store): State<SharedNotes>,
    Path(id): Path<u64>,
) -> Result<Json<Note>, StatusCode> {
    let notes = store.lock().unwrap();
    notes
        .iter()
        .find(|n| n.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn add_note(
    State(store): State<SharedNotes>,
    Json(draft): Json<DraftNote>,
) -> (StatusCode, Json<Note>) {
    let mut notes = store.lock().unwrap();
    let note = Note {
        id: (notes.len() as u64) + 1,
        text: draft.text,
    };
    notes.push(note.clone());
    (StatusCode::CREATED, Json(note))
}

pub fn app() -> Router {
    let store: SharedNotes = Arc::new(Mutex::new(Vec::new()));
    Router::new()
        .route("/notes", get(list_notes).post(add_note))
        .route("/notes/{id}", get(get_note))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    println!("http://127.0.0.1:8080/notes");
    axum::serve(listener, app()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_notes_api_round_trip() {
        let router = app();

        let create_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/notes")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"text":"milk"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_resp.status(), StatusCode::CREATED);
        let body = create_resp.into_body().collect().await.unwrap().to_bytes();
        let created: Note = serde_json::from_slice(&body).unwrap();
        assert_eq!(created, Note { id: 1, text: "milk".into() });

        let get_resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/notes/1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_resp.status(), StatusCode::OK);

        let missing_resp = router
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/notes/999")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing_resp.status(), StatusCode::NOT_FOUND);
    }
}
