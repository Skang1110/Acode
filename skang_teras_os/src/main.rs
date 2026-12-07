use axum::{routing::{get, post, delete}, Router, Json, extract::Path};
use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use chrono::Local;

#[derive(Clone, Serialize, Deserialize)]
struct Task { id: String, date: String, title: String, done: bool, time: String }
#[derive(Clone, Serialize, Deserialize)]
struct Wallet { id: String, date: String, kind: String, amount: i64, category: String, note: String }
#[derive(Clone, Serialize, Deserialize)]
struct Category { id: String, name: String, icon: String }
#[derive(Clone, Serialize, Deserialize)]
struct Target { id: String, label: String, amount: i64 }

#[derive(Clone, Default)]
struct Db { tasks: Vec<Task>, wallets: Vec<Wallet>, cats: Vec<Category>, targets: Vec<Target> }

type State = Arc<Mutex<Db>>;

#[tokio::main]
async fn main() {
    let db: State = Arc::new(Mutex::new(Db{
        cats: vec![
            Category{id:"1".into(), name:"Makan".into(), icon:"🍔".into()},
            Category{id:"2".into(), name:"Transport".into(), icon:"🛵".into()},
            Category{id:"3".into(), name:"Gaji".into(), icon:"💰".into()},
            Category{id:"4".into(), name:"Jajan".into(), icon:"🧋".into()},
        ],
        targets: vec![Target{id:"1".into(), label:"Max Keluar Harian".into(), amount:50000}],
        ..Default::default()
    }));

    let quotes = vec![
        "Lu gak bisa ngatur hujan, tapi lu bisa bawa payung.",
        "Kalah 15x itu bukan gagal, itu latihan.",
        "Fokus sama yang bisa lu kontrol, bre.",
        "Dompet tipis bukan aib, yang aib itu gak mau berubah.",
        "Tenang itu bukan lemah, tenang itu ngerti kapan harus gas.",
        "Hari ini lu ngapain aja? Jawab pake aksi, bukan janji.",
        "Jangan kejar duit, kejar sistemnya. Duit ngikut.",
        "Rebahan boleh, tapi jangan jadi profesi.",
    ];

    let q = quotes.clone();
    let app = Router::new()
        .route("/api/now", get(|| async move { Json(serde_json::json!({"now": Local::now().format("%H:%M:%S").to_string(), "date": Local::now().format("%d %B %Y").to_string()})) }))
        .route("/api/quote", get(move || { let q2=q.clone(); async move { let i = (Local::now().timestamp() as usize) % q2.len(); Json(serde_json::json!({"quote": q2[i]})) }}))
        .route("/api/tasks", get({let s=db.clone(); move || {let s=s.clone(); async move { Json(s.lock().unwrap().tasks.clone()) }}}))
        .route("/api/tasks", post({let s=db.clone(); move |Json(mut t): Json<Task>| {let s=s.clone(); async move { t.id=uuid::Uuid::new_v4().to_string(); t.time=Local::now().format("%H:%M").to_string(); s.lock().unwrap().tasks.push(t.clone()); Json(t) }}}))
        .route("/api/tasks/:id", delete({let s=db.clone(); move |Path(id): Path<String>| {let s=s.clone(); async move { s.lock().unwrap().tasks.retain(|x| x.id!=id); Json(serde_json::json!({"ok":true})) }}}))
        .route("/api/tasks/:id/toggle", post({let s=db.clone(); move |Path(id): Path<String>| {let s=s.clone(); async move { for t in &mut s.lock().unwrap().tasks { if t.id==id { t.done=!t.done; } } Json(serde_json::json!({"ok":true})) }}}))
        .route("/api/wallet", get({let s=db.clone(); move || {let s=s.clone(); async move { Json(s.lock().unwrap().wallets.clone()) }}}))
        .route("/api/wallet", post({let s=db.clone(); move |Json(mut w): Json<Wallet>| {let s=s.clone(); async move { w.id=uuid::Uuid::new_v4().to_string(); s.lock().unwrap().wallets.push(w.clone()); Json(w) }}}))
        .route("/api/wallet/:id", delete({let s=db.clone(); move |Path(id): Path<String>| {let s=s.clone(); async move { s.lock().unwrap().wallets.retain(|x| x.id!=id); Json(serde_json::json!({"ok":true})) }}}))
        .route("/api/categories", get({let s=db.clone(); move || {let s=s.clone(); async move { Json(s.lock().unwrap().cats.clone()) }}}))
        .route("/api/categories", post({let s=db.clone(); move |Json(mut c): Json<Category>| {let s=s.clone(); async move { c.id=uuid::Uuid::new_v4().to_string(); s.lock().unwrap().cats.push(c.clone()); Json(c) }}}))
        .route("/api/categories/:id", delete({let s=db.clone(); move |Path(id): Path<String>| {let s=s.clone(); async move { s.lock().unwrap().cats.retain(|x| x.id!=id); Json(serde_json::json!({"ok":true})) }}}))
        .route("/api/targets", get({let s=db.clone(); move || {let s=s.clone(); async move { Json(s.lock().unwrap().targets.clone()) }}}))
        .route("/api/targets", post({let s=db.clone(); move |Json(mut t): Json<Target>| {let s=s.clone(); async move { t.id=uuid::Uuid::new_v4().to_string(); s.lock().unwrap().targets.push(t.clone()); Json(t) }}}))
        .route("/api/targets/:id", delete({let s=db.clone(); move |Path(id): Path<String>| {let s=s.clone(); async move { s.lock().unwrap().targets.retain(|x| x.id!=id); Json(serde_json::json!({"ok":true})) }}}))
        .route("/api/weekly", get({let s=db.clone(); move || {let s=s.clone(); async move {
            let db = s.lock().unwrap();
            let done = db.tasks.iter().filter(|t| t.done).count();
            let masuk: i64 = db.wallets.iter().filter(|w| w.kind=="masuk").map(|w| w.amount).sum();
            let keluar: i64 = db.wallets.iter().filter(|w| w.kind=="keluar").map(|w| w.amount).sum();
            Json(serde_json::json!({"tasks_done":done,"masuk":masuk,"keluar":keluar,"sisa":masuk-keluar}))
        }}}))
        .nest_service("/", ServeDir::new("static"))
        .layer(CorsLayer::permissive());

    println!("SKANG TERAS OS JALAN DI http://localhost:3000");
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap()).serve(app.into_make_service()).await.unwrap();
}