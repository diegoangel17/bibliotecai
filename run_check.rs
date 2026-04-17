use lancedb::connect;
use std::sync::Arc;
use tokio::runtime::Runtime;

async fn test() {
   let db = connect("data/lancedb").execute().await.unwrap();
   let table = db.open_table("dummy").execute().await.unwrap();
   let query_vector = vec![0.0f32; 384];
   
   let _ = table.vector_search(query_vector);
   // let _ = table.query().nearest_to(query_vector).unwrap();
}
