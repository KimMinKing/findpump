# Quick Start - 단일 파일 추적기

## 1. 프로젝트 설정

```bash
# 폴더 생성 및 이동
mkdir wallet-tracker
cd wallet-tracker

# Cargo.toml 파일 생성
cat > Cargo.toml << EOF
[package]
name = "wallet-tracker"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1.0"
clap = { version = "4.0", features = ["derive"] }
futures-util = "0.3"
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }
tokio-tungstenite = "0.20"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
chrono = "0.4"
hyper = { version = "0.14", features = ["client"] }
EOF
```

## 2. 추적기 파일 복사

`wallet_tracker.rs` 파일을 프로젝트 폴더에 복사하세요.

## 3. 실행

```bash
# API 키 설정
export HELIUS_API_KEY="your_api_key_here"

# 단일 지갑 추적
cargo run -- -k $HELIUS_API_KEY -w 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU

# 여러 지갑 추적
cargo run -- -k $HELIUS_API_KEY -w 7xKXtg2...sgAsU -w 111111...111111

# Jupiter만 추적
cargo run -- -k $HELIUS_API_KEY -w 7xKXtg2...sgAsU --programs jupiter
```

## 4. 실행 스크립트 사용

```bash
# track.sh 스크립트 복사 후 실행
./track.sh -k $HELIUS_API_KEY -w 7xKXtg2...sgAsU
```

## 5. 배포

```bash
# 릴리즈 빌드
cargo build --release

# 실행 파일 복사
cp target/release/wallet-tracker /usr/local/bin/
```

이제 다른 프로젝트에서 이 추적기를 가져다 쓰기 위해 필요한 것은 단지 이 파일 몇 개뿐입니다!