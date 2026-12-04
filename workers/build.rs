fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=../resources/views");
    println!("cargo::rerun-if-changed=../database/migrations");
    laravel_workers::broadcast_build::write_receiver(".broadcast.mjs")?;
    laravel_workers::workflow_build::write_entrypoint(".workflow.mjs")?;
    laravel_workers::vite_build::starter()
}
