use dotenv::dotenv;
use std::env;

fn main()
{
   dotenv().ok();

   let API_URL = env::var("API_URL").expect("API_URL not set");
   let API_HOST = env::var("API_HOST").expect("API_HOST not set");
   let API_MODEL = env::var("API_MODEL").expect("API_MODEL not set");
   let API_PORT = env::var("API_PORT").expect("API_PORT not set");

   let args: Vec<String> = env::args().skip(1).collect();
   let prompt = args.join(" ");

   println!("{:?}", prompt);
}
