use axum::{Router, http::StatusCode, routing::get,Json  , response::IntoResponse} ;
use serde_json::json;
async fn health_check()-> & 'static  str {
     return  "Taskflow api is connected Successfully....";

}

async fn get_Status()-> StatusCode{
    return StatusCode::OK;

}

async fn get_Server_Info()-> Json<serde_json::Value>{
    Json(json!({
        "Status":"200",
        "message":"API is running as expected"
    }))
}
 async fn get_Status_Info ()->impl IntoResponse{
     (
        StatusCode::OK,
        "All 3 apis are running perfectly..."
     )

 }   
    




#[tokio::main]
async fn main(){ 
    let app= Router:: new().route("/health_check",get(health_check) ).route("/status",get(get_Status)).route("/server_info",get(get_Server_Info)).route("/server_status", get(get_Status_Info));

    let listener=tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
      println!("Server running on http://localhost:3000");

    axum::serve(listener , app).await.unwrap();




}