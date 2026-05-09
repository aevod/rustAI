use serde_json::json;
use reqwest::blocking::Client;
use std::env;

fn main()
{
   let api_url = "api/generate";
   let api_host = "localhost";
   let api_model = "qwen2.5:7b";
   let api_port = "11434";
   let sys_prompt = "Ты AI assistant для Linux и программирования. Отвечай кратко. Без markdown. Без длинных объяснений. Если вопрос про CLI — сначала команда, потом максимум 1 короткое объяснение.";

   let uri = format!("http://{api_host}:{api_port}/{api_url}");

   let args: Vec<String> = env::args().skip(1).collect();
   let prompt = args.join(" ");
   let prompt = format!("{sys_prompt}\n{prompt}");

   let body = json!({
       "model": api_model,
       "prompt": prompt,
       "stream": false
   });
   let client = Client::new();
   let res = client.post(uri)
       .json(&body)
       .send()
       .expect("fail");

    let json: serde_json::Value = res.json().expect("fail");
    println!("{}", json["response"].as_str().unwrap_or("error"));
}
