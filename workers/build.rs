fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=../resources/views");
    println!("cargo::rerun-if-changed=../database/migrations");
    laravel_workers::entrypoint_build::Entrypoint::new("./build/worker/shim.mjs")
        .durable_object("IncidentTimeline")
        .broadcast_receiver("FeatureLive", Some("launch.presence"))
        .workflow("IncidentFollowup", "incidents.acknowledgement", Some("id"))
        .write(".entry.mjs")?;
    laravel_workers::vite_build::starter()
}
