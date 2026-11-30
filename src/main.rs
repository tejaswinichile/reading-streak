use axum::{http::header, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::{env, net::SocketAddr};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Deserialize)]
struct OtpRequest { channel: String, destination: String, language: Option<String> }
#[derive(Deserialize)]
struct OtpVerify { channel: String, destination: String, code: String }
#[derive(Deserialize)]
struct Register { name: String, book_title: String, channel: String, destination: String, language: Option<String> }
#[derive(Deserialize)]
struct ReadingEntry { channel: String, destination: String, pages: i32 }
#[derive(Serialize)]
struct ApiMessage { ok: bool, message_en: String, message_mr: String }

async fn health() -> Json<ApiMessage> {
    Json(ApiMessage { ok:true, message_en:"Service is running".into(), message_mr:"सेवा सुरू आहे".into() })
}
async fn request_otp(Json(req): Json<OtpRequest>) -> Json<ApiMessage> {
    // SECURITY NOTE: delivery is deliberately a stub. Never expose OTPs in production.
    // Integrate a real transactional email provider and SMS gateway, then persist a salted/hash OTP.
    let valid_channel = req.channel == "email" || req.channel == "phone";
    let valid_destination = if req.channel == "email" {
        req.destination.contains('@') && req.destination.rsplit('@').next().unwrap_or("").contains('.')
    } else {
        let digits: String = req.destination.chars().filter(|c| c.is_ascii_digit()).collect();
        digits.len() >= 10 && digits.len() <= 15
    };
    let (en,mr) = if valid_channel && valid_destination {
        ("OTP delivery provider must be configured before verification can be used.",
         "OTP पाठवण्यासाठी ई-मेल किंवा SMS सेवा जोडणे आवश्यक आहे.")
    } else {
        ("Enter a valid email address or phone number.",
         "कृपया योग्य ई-मेल पत्ता किंवा मोबाईल क्रमांक टाका.")
    };
    Json(ApiMessage {ok:valid_channel && valid_destination, message_en:en.into(), message_mr:mr.into()})
}
async fn verify_otp(Json(_req): Json<OtpVerify>) -> Json<ApiMessage> {
    Json(ApiMessage {ok:false, message_en:"OTP verification is not enabled until a delivery provider and secure OTP store are configured.".into(),
        message_mr:"OTP पाठवण्याची सेवा आणि सुरक्षित OTP साठवण जोडल्याशिवाय पडताळणी सुरू होणार नाही.".into()})
}
async fn register(Json(_req): Json<Register>) -> Json<ApiMessage> {
    Json(ApiMessage {ok:false, message_en:"Registration is disabled until OTP verification and database migrations are configured.".into(),
        message_mr:"OTP पडताळणी आणि डेटाबेसची मांडणी पूर्ण होईपर्यंत नोंदणी सुरू होणार नाही.".into()})
}
async fn submit_entry(Json(req): Json<ReadingEntry>) -> Json<ApiMessage> {
    if req.pages < 0 || req.pages > 5000 {
        return Json(ApiMessage {ok:false, message_en:"Enter a whole number from 0 to 5000. Zero is allowed.".into(),
            message_mr:"० ते ५००० मधील पूर्णांक टाका. शून्य ग्राह्य आहे.".into()});
    }
    Json(ApiMessage {ok:false, message_en:"Daily submission requires a verified participant and database setup.".into(),
        message_mr:"दैनंदिन नोंदीसाठी पडताळलेला सहभागी आणि डेटाबेस आवश्यक आहे.".into()})
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry().with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer()).init();
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/otp/request", post(request_otp))
        .route("/api/otp/verify", post(verify_otp))
        .route("/api/register", post(register))
        .route("/api/reading", post(submit_entry))
        .route("/", get(|| async { axum::response::Html(include_str!("../frontend/index.html")) }))
        .route("/logo.jpeg", get(|| async {
            ([(header::CONTENT_TYPE, "image/jpeg")], include_bytes!("../frontend/logo.jpeg").as_slice())
        }))
        .route("/community-background.jpg", get(|| async {
            ([(header::CONTENT_TYPE, "image/jpeg")], include_bytes!("../frontend/community-background.jpg").as_slice())
        }))
        .layer(TraceLayer::new_for_http());
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = env::var("PORT").unwrap_or_else(|_| "3000".into()).parse().expect("PORT must be a number");
    let addr: SocketAddr = format!("{host}:{port}").parse().expect("invalid HOST/PORT");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind failed");
    tracing::info!("Listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
