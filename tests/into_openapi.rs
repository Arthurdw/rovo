use rovo::aide::axum::IntoApiResponse;
use rovo::aide::openapi::OpenApi;
use rovo::extract::State;
use rovo::response::Json;
use rovo::routing::get;
use rovo::schemars::JsonSchema;
use rovo::{rovo, Router};
use serde::Serialize;
use tower::ServiceExt;

#[derive(Clone)]
struct AppState;

#[derive(Clone)]
struct OtherState;

#[derive(Serialize, JsonSchema)]
struct Item {
    id: u64,
}

/// Get item
///
/// # Responses
///
/// 200: Json<Item> - Item retrieved
#[rovo]
async fn get_item(State(_state): State<AppState>) -> impl IntoApiResponse {
    Json(Item { id: 1 })
}

/// Get other item
///
/// # Responses
///
/// 200: Json<Item> - Item retrieved
#[rovo]
async fn get_other(State(_state): State<OtherState>) -> impl IntoApiResponse {
    Json(Item { id: 2 })
}

fn titled(title: &str) -> OpenApi {
    let mut api = OpenApi::default();
    api.info.title = title.to_string();
    api
}

fn paths(api: &OpenApi) -> Vec<&str> {
    let paths = api.paths.as_ref().expect("spec should have paths");
    paths.paths.keys().map(String::as_str).collect()
}

#[test]
fn uses_the_spec_from_with_oas() {
    let api = Router::<AppState>::new()
        .route("/items", get(get_item))
        .with_oas(titled("My API"))
        .into_openapi();

    assert_eq!(api.info.title, "My API");
    assert_eq!(paths(&api), ["/items"]);
    assert!(api.components.unwrap().schemas.contains_key("Item"));
}

#[test]
fn starts_from_an_empty_spec_without_with_oas() {
    let api = Router::<AppState>::new()
        .route("/items", get(get_item))
        .into_openapi();

    assert_eq!(api.info.title, "");
    assert_eq!(paths(&api), ["/items"]);
}

#[test]
fn includes_nested_routers_with_their_own_state() {
    let api = Router::<()>::new()
        .nest(
            "/a",
            Router::new()
                .route("/items", get(get_item))
                .with_state(AppState),
        )
        .nest(
            "/b",
            Router::new()
                .route("/items", get(get_other))
                .with_state(OtherState),
        )
        .with_oas(titled("Nested"))
        .into_openapi();

    assert_eq!(paths(&api), ["/a/items", "/b/items"]);
}

#[tokio::test]
async fn matches_the_served_spec_after_with_state() {
    let router = || {
        Router::new()
            .route("/items", get(get_item))
            .with_oas(titled("My API"))
            .with_state(AppState)
    };

    let request = rovo::http::Request::get("/api.json")
        .body(axum::body::Body::empty())
        .unwrap();
    let response = router().finish().oneshot(request).await.unwrap();
    let served = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    assert_eq!(
        serde_json::to_vec(&router().into_openapi()).unwrap(),
        served
    );
}
