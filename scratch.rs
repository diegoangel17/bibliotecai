use anyhow::Result;
use lancedb::connect;
use futures_util::StreamExt;

async fn test() -> Result<()> {
    let db = connect("data/lancedb").execute().await?;
    let table = db.open_table("dummy").execute().await?;
    let query_vector: Vec<f32> = vec![0.0; 384];

    let mut stream = table.vector_search(query_vector).unwrap().limit(5).execute().await?;
    
    while let Some(batch) = stream.next().await {
        let batch = batch?;
        println!("{:?}", batch);
    }
    
    Ok(())
}
