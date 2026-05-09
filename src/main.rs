use dotenv::dotenv;
use serde_json::json;
use reqwest::blocking::Client;
use std::env;

fn main()
{
   dotenv().ok();

   let API_URL = env::var("API_URL").expect("API_URL not set");
   let API_HOST = env::var("API_HOST").expect("API_HOST not set");
   let API_MODEL = env::var("API_MODEL").expect("API_MODEL not set");
   let API_PORT = env::var("API_PORT").expect("API_PORT not set");
   let sysPrompt = "Ты AI assistant для Linux и программирования. Отвечай кратко. Без markdown. Без длинных объяснений. Если вопрос про CLI — сначала команда, потом максимум 1 короткое объяснение.";

   let URI = format!("http://{API_HOST}:{API_PORT}/{API_URL}");

   let args: Vec<String> = env::args().skip(1).collect();
   let prompt = args.join(" ");
   let prompt = format!("{sysPrompt}\n{prompt}");

   let body = json!({
       "model": API_MODEL,
       "prompt": prompt,
       "stream": false
   });
   let client = Client::new();
   let res = client.post(URI)
       .json(&body)
       .send()
       .expect("fail");

    let json: serde_json::Value = res.json().expect("fail");
    println!("{}", json["response"].as_str().unwrap_or("error"));
}
