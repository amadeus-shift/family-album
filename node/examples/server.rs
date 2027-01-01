//! Helps emulators on this computer find each other: `cargo run --example server`.
use kitsune2_bootstrap_srv::{BootstrapSrv, Config};

fn main() {
    let config = Config { listen_address_list: vec![([127, 0, 0, 1], 5000).into()], ..Config::testing() };
    let server = BootstrapSrv::new(config).unwrap();
    println!("listening on {:?}", server.listen_addrs());
    loop {
        std::thread::park();
    }
}
