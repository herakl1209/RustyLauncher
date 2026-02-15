pub async fn ping_ely() -> bool {
    reqwest::Client::new()
        .head("https://ely.by/")
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .is_ok()
}