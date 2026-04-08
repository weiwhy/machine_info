use base64::prelude::BASE64_STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Machine {
    hostname: String,
    uid: String,
    mac: String,
    username: String,
    os: String,
    arch: String,
}

fn main() {
    let hostname = whoami::fallible::hostname().unwrap_or_else(|_| "unknown".to_owned());
    let uid = machine_uid::get().unwrap_or_else(|_| "".to_owned());
    let mac = if let Ok(Some(ma)) = mac_address::get_mac_address() {
        BASE64_STANDARD.encode(ma.bytes())
    } else {
        "".to_owned()
    };
    let username = whoami::username();
    let os = whoami::distro();
    let arch = format!("{:?}", whoami::arch());

    let machine = Machine {
        hostname,
        uid,
        mac,
        username,
        os,
        arch,
    };

    let json = serde_json::to_string_pretty(&machine).unwrap();
    println!("{}", json);
}
