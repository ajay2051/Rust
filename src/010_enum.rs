#[derive(Debug)]
enum IpAddrKind {
    V4(String),
    V6(String),
}

struct IPAddr {
    kind: IpAddrKind,
    address: String,
}

pub fn route(ip: String, kind: IpAddrKind) {
    println!("IP is {} of {:#?}", ip, kind);
}

pub fn enum_fn() {
    route(
        String::from("127.0.0.1"),
        IpAddrKind::V4(String::from("V6")),
    );
}

let home = IpAddr::V4(String::from("127.0.0.1"));

let loopback = IpAddr::V6(String::from("::1"));

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
