# Wallet Tracker - 단일 파일 버전

단일 Rust 파일로 구성된 Solana 지갑 트랜잭션 실시간 추적기.

## 특징

- ✅ **단일 파일**: `wallet_tracker.rs` 하나로 모든 기능 구현
- ✅ **독립 실행**: 별도의 프로젝트 없이 바로 실행 가능
- ✅ **실시간 추적**: WebSocket을 통한 트랜잭션 실시간 감지
- ✅ **프로그램 필터링**: Jupiter, Raydium 등 특정 DEX만 필터링 가능
- ✅ **간단한 출력**: JSON 또는 간단한 텍스트 형식
- ✅ **여러 지갑**: 한 번에 여러 지갑 동시 추적

## 사용법

### 기본 실행

```bash
cargo run -- -k YOUR_HELIUS_API_KEY -w 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU
```

### 여러 지갑 추적

```bash
cargo run -- -k YOUR_API_KEY -w 7xKXtg2...sgAsU -w 111111...111111
```

### Jupiter 트랜잭션만 추적

```bash
cargo run -- -k YOUR_API_KEY -w 7xKXtg2...sgAsU --programs jupiter
```

### JSON 출력

```bash
cargo run -- -k YOUR_API_KEY -w 7xKXtg2...sgAsU --output json
```

### 로그 레벨 조절

```bash
cargo run -- -k YOUR_API_KEY -w 7xKXtg2...sgAsU --log-level debug
```

## 옵션

| 옵션 | 설명 | 기본값 |
|------|------|--------|
| `-k, --api-key` | Helius API 키 (필수) | - |
| `-w, --wallets` | 추적할 지갑 주소 | - |
| `--programs` | 필터링할 프로그램 (jupiter, raydium, all) | all |
| `--output` | 출력 형식 (json, simple) | simple |
| `--log-level` | 로그 레벨 | info |

## 환경 변수

```bash
export HELIUS_API_KEY="your_api_key_here"
```

## 출력 예시

### Simple 출력
```
[12:34:56] 7xKXtg2...sgAsU | 5ynQmWM2...fJY | Block: 123456789 | Jupiter | Fee: 5000 lamports
```

### JSON 출력
```json
{
  "timestamp": "2024-01-01T12:34:56Z",
  "wallet": "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU",
  "signature": "5ynQmWM2tY1sxoMk5G6Xv1d31kGd7BFb9WkGsGGu5fJY",
  "block": 123456789,
  "program": "Jupiter",
  "fee_lamports": 5000
}
```

## 설치

```bash
# 프로젝트 생성
cargo new wallet-tracker
cd wallet-tracker

# Cargo.toml 설정 후
cargo run -- -k YOUR_API_KEY -w YOUR_WALLET_ADDRESS
```

## 의존성 설치

```bash
cargo add anyhow clap futures-util serde_json tokio tokio-tungstenite tracing tracing-subscriber chrono hyper
```

## 빌드

```bash
cargo build --release
```

## 실행 파일 위치

- Linux/macOS: `target/release/wallet-tracker`
- Windows: `target\release\wallet-tracker.exe`