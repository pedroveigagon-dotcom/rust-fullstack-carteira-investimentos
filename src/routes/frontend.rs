use askama::Template;
use axum::{
    Form, Router,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::Deserialize;

use crate::{
    app::AppState,
    auth::user::{UnauthenticatedUser, User},
    error::AppError,
    models::{Asset, UserAsset},
    repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/logout", axum::routing::post(logout))
        .route("/portfolio/buy", axum::routing::post(buy_asset))
        .route("/assets/new", axum::routing::post(create_asset))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

async fn login(
    repository: Repository,
    jar: CookieJar,
    Form(request): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = match unauth_user.authenticate(&repository).await {
        Ok(user) => user,
        Err(AppError::UserDoesNotExist) => unauth_user.register(&repository).await?,
        Err(other_err) => return Err(other_err),
    };

    let token = user.auth_token()?;
    let cookie = Cookie::build(("token", token))
        .path("/")
        .http_only(true);

    Ok((jar.add(cookie), Redirect::to("/")))
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage {
    username: String,
    total_value: f64,
    user_assets: Vec<UserAsset>,
    assets: Vec<Asset>,
}

async fn index(
    maybe_user: Option<User>,
    repository: Repository,
) -> Result<Response, AppError> {
    let user = match maybe_user {
        Some(user) => user,
        None => return Ok(Redirect::to("/login").into_response()),
    };

    let user_assets = repository.list_user_assets(user.id()).await?;
    let assets = repository.list_assets().await?;

    let total_value: f64 = user_assets
        .iter()
        .map(|ua| ua.quantity * ua.unit_value)
        .sum();

    let page = DashboardPage {
        username: user.username().clone(),
        total_value,
        user_assets,
        assets,
    };

    let html = page.render()?;
    Ok(Html(html).into_response())
}

#[derive(Deserialize)]
struct BuyAssetForm {
    asset_id: i64,
    quantity: f64,
}

async fn buy_asset(
    maybe_user: Option<User>,
    repository: Repository,
    Form(form): Form<BuyAssetForm>,
) -> Result<impl IntoResponse, AppError> {
    let user = match maybe_user {
        Some(user) => user,
        None => return Err(AppError::MissingAuthorization),
    };

    repository
        .buy_user_asset(user.id(), form.asset_id, form.quantity)
        .await?;

    Ok(Redirect::to("/"))
}

#[derive(Deserialize)]
struct CreateAssetForm {
    name: String,
    unit_value: f64,
}

async fn create_asset(
    maybe_user: Option<User>,
    repository: Repository,
    Form(form): Form<CreateAssetForm>,
) -> Result<impl IntoResponse, AppError> {
    let _user = match maybe_user {
        Some(user) => user,
        None => return Err(AppError::MissingAuthorization),
    };

    repository
        .create_asset(form.name, form.unit_value)
        .await?;

    Ok(Redirect::to("/"))
}

async fn logout(jar: CookieJar) -> impl IntoResponse {
    let cookie = Cookie::build(("token", ""))
        .path("/")
        .http_only(true);
    (jar.remove(cookie), Redirect::to("/login"))
}

