use reqwest;
use serde_json::json;


pub async fn meta_basic_get(api_key: String) -> Result<(), reqwest::Error> {
    let model = "Llama-4-Maverick-17B-128E-Instruct-FP8";
    let url = "https://api.llama.com/v1/chat/completions"; 
    let llm_role = "system";
    let llm_content = "Payment Card Systems Expert";
    let user_role = "user";
    let prompt = "Hi, can you help me find a good dentist in the bay area? I want someone who can help me cavities/crowns, within Los Altos area, also i have dental insurance."; 
    let client = reqwest::Client::new();
    let request_body = json!({
        "model": model,
        "messages": [
            {"role":llm_role, "content": llm_content},
            {"role": user_role, "content": prompt},
        ]
    });
    let res = client.post(url)
              .header("Authorization", format!("Bearer {}", api_key))
              .header("Content-Type", "application/json")
              .json(&request_body)
              .send().await?;
    
    println!("Status: {}", res.status());
    println!("Response: {}", res.text().await?);
    Ok(())
}   