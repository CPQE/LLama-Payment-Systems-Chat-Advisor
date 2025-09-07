use reqwest;
use std::env; 
mod meta; 

#[tokio::main]
async fn main() -> Result<(), reqwest::Error>{
    let api_key = match env::var("LLAMA_API_KEY") {
        Ok(val) => val,
        Err(e) => panic!("Error reading LLAMA API KEY: {}", e),
    };
    let api_key = api_key.trim_matches('"'); 
    // let api_key = env::var("LLAMA_API_KEY").expect("LLAMA_API_KEY is not set");
    meta::meta_basic_get(api_key.to_string()).await?; 
    Ok(())
}
// #[derive(Debug, Deserialize, Serialize)]
// struct RandomUser {
//     email: String,
//     name: UserName,
// }

// #[derive(Debug, Deserialize, Serialize)]
// struct UserName {
//     title: String,
//     first: String,
//     last: String,
// }

// #[derive(Debug, Deserialize, Serialize)]
// struct ApiResponse {    
//     results: Vec<RandomUser>,
// }

// #[tokio::main]
// async fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let client = reqwest::Client::new();
//     let url = format!("https://randomuser.me/api/?results={}", 10);
//     let response = client.get(url).send().await?;
//     let body = response.text().await?;
//     let users: ApiResponse = serde_json::from_str(&body)?;

//     users.results.iter().for_each(|user| {
//         println!("{} {}. {} - {}", user.name.title, user.name.first, user.name.last, user.email);
//     });

//     Ok(())
// }