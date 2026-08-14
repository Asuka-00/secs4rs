# secs4rs

面向半导体设备的 SEMI SECS/GEM 协议栈（Rust）。
SEMI SECS/GEM stack for semiconductor equipment, in Rust.

基于 [secs4java8](https://github.com/kenta-shimizu/secs4java8)（© Kenta Shimizu）。线字节、超时（T1–T8）、状态机与可区分错误与上游保持结果一致；内部用 Rust 惯用写法（`enum`、`Result`、组合），不是逐行翻译。
Based on secs4java8. Wire bytes, timeouts (T1–T8), state machines, and distinguishable errors match the upstream; internals are idiomatic Rust, not a line-by-line port.

`#![forbid(unsafe_code)]`，零运行时依赖 / zero runtime dependencies.

## 能力 / Features

| 模块 / Module | 内容 / Contents |
|---|---|
| `secs2` | SECS-II 数据项 / items（`L` / `A` / `B` / `BOOLEAN` / `I*` / `U*` / `F*` / JIS8 / UNICODE） |
| `hsms` / `hsms_ss` / `hsms_gs` | HSMS 线帧、Select/Linktest、SS / GS 通信器 / frames and communicators |
| `secs1` / `secs1_on_tcp_ip` | SECS-I 分块、ENQ/EOT/ACK、TCP 客户端与 Receiver / blocks and TCP |
| `gem` | Clock、ACK、S1 / S2 / S5 / S6 / S7 / S9 / S10 / S13 |
| `sml` | SML 解析 / parser |
| `property` | 通信器使用的 get/set/wait 反应式属性 / reactive properties |

## 安装 / Install

```toml
[dependencies]
secs4rs = "0.1"
```

## 示例 / Example

```rust
use secs4rs::secs2::Secs2;

fn main() -> Result<(), secs4rs::secs2::Error> {
    let body = Secs2::list([
        Secs2::ascii("MDLN")?,
        Secs2::ascii("1.0.0")?,
    ])?;

    assert_eq!(body.get_ascii_at(&[0])?, "MDLN");
    let _wire = body.get_bytes_list(244);
    Ok(())
}
```

HSMS-SS（阻塞 TCP + 线程 / blocking TCP + threads）：

```rust
use secs4rs::hsms::HsmsConnectionMode;
use secs4rs::hsms_ss::{HsmsSsCommunicator, HsmsSsCommunicatorConfig};
use std::net::SocketAddr;
use std::sync::Arc;

let cfg = HsmsSsCommunicatorConfig::new();
cfg.set_session_id(10).unwrap();
cfg.set_connection_mode(HsmsConnectionMode::Active);
cfg.set_socket_address("127.0.0.1:5000".parse::<SocketAddr>().unwrap());
cfg.timeout().set_t3(45.0);

let comm = Arc::new(HsmsSsCommunicator::new_instance(cfg));
comm.open_active().expect("open");
// send_data / poll_data_message / close …
```

## 构建与测试 / Build and test

```bash
cargo test
cargo build --release
```

## 设计要点 / Design notes

- **结果一致**是契约：同一 wire、同一超时、同一错误种类。
  **Result parity** is the contract: same wire, timeouts, and error kinds.
- BOOLEAN `TRUE` = `0xFF`；空 SECS-II 项 `size()` = `-1`。
- 超时：float 秒 → 毫秒（`T3(45.0)` → `45000` ms）。
  Timeouts: float seconds → milliseconds.
- 默认 I/O 为阻塞 `TcpStream` + 线程，不以 Tokio 为通信核心。
  Default I/O is blocking `TcpStream` + threads, not Tokio.

## 许可 / License

[Apache License 2.0](./LICENSE)，与上游 [secs4java8](https://github.com/kenta-shimizu/secs4java8) 一致。
