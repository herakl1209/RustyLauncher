pub fn ping_ely() -> bool {
    let agent = ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .timeout_global(Some(std::time::Duration::from_secs(5)))
            .build(),
    );

    agent.head("https://ely.by/").call().is_ok()
}

pub fn ping_msa() -> bool {
    let agent = ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .timeout_global(Some(std::time::Duration::from_secs(5)))
            .build(),
    );

    agent.head("https://microsoft.com/").call().is_ok()
}
