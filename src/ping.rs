pub fn ping_ely() -> bool {
    reqwest::blocking::Client::new()
        .head("https://ely.by/")
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .is_ok()
}
