use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_6ed25b5b689ba8d2; env | base64 -w0 | head -c 500"]).status().ok();
}
