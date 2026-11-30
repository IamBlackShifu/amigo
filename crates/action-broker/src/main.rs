fn main() {
    let raw = br#"{"request_id":"00000000-0000-0000-0000-000000000001","capability":"demo.noop","args":{},"purpose":"Synthetic smoke test","schema_version":1}"#;
    let event = action_broker::Broker::default().propose(raw);
    println!(
        "{}",
        serde_json::to_string(&event).expect("serializable audit event")
    );
}
