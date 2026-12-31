fn main() {
    let snap = localtop_core::collect_mock_snapshot();
    println!("{}", serde_json::to_string_pretty(&snap).unwrap());
}
