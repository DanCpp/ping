use std::{env, time::Duration};
use http_timings::from_string;

fn main() {
    let args: Vec<String> = env::args().collect();

    assert_eq!(args.len(), 2);

    let url: &str = &args[1];
    let timeout: Option<Duration> = Some(Duration::from_secs(5));

    let response = from_string(url, timeout);
    match response {
        Ok(response) => {
            println!("Response status: {:?}", response.status);
            println!("Response timing: {:?}", response.timings.http_send.total());
            if let Some(info) = response.certificate_information {
                println!("Is active: {:?}", info.is_active);
            }
        },
        Err(error) => {
            println!("Error occured: {:?}", error);
        }
    }
}
