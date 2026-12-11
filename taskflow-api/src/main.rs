use axum::{Json, Router, extract::Path, http::StatusCode, response::IntoResponse, routing::get} ;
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
 
 async fn get_products()-> & 'static str {
        return "Get Request to Product API"
 }


 async fn  create_products()-> Json<serde_json::Value>{
    
    Json(json!(
       [ {
           
            "id":"100",
            "Name":"iPhone 18",
            "Desc":"Better camera  more better person."
        },
        {
           "id":"101",
            "Name":"Macbook Air ",
            "Desc":"16 GB Ram  | 1TB SSD | With 1 Year warranty"
        }]
    ))
 }
  async fn delete_products(Path(id):Path<u32>)->  String {
//     this doensnt work we cant print path id. use format and return type should be String not & 'static str
//    return "Deleted product {id}" ;
   format!("Deleted produxt {id}")
  }

  async fn get_product_by_id(Path(id):Path<u32>)-> String{
    format!(" Get request for product:->  {id}")
  }





#[tokio::main]
async fn main(){ 
  //  let app= Router:: new().route("/health_check",get(health_check) ).route("/status",get(get_Status)).route("/server_info",get(get_Server_Info)).route("/server_status", get(get_Status_Info));
    let app =Router :: new().route("/products", get(get_products).post(create_products)).route("/products/{id}",get(get_product_by_id).delete(delete_products));

    let listener=tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
      println!("Server running on http://localhost:3000");

    axum::serve(listener , app).await.unwrap();




}