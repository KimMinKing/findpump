use anyhow::Result;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{debug, error, info, warn};

/// Solana 지갑 트랜잭션 추적기
#[derive(Parser)]
#[command(name = "wallet-tracker")]
#[command(about = "Track Solana wallet transactions in real-time")]
struct Args {
    /// Helius API Key
    #[arg(short, long, env = "HELIUS_API_KEY")]
    api_key: String,

    /// 추적할 지갑 주소 (쉼표로 여러 개)
    #[arg(short, long, value_delimiter = ',')]
    wallets: Vec<String>,

    /// 출력 형식 (json, simple)
    #[arg(short, long, default_value = "simple")]
    output: String,

    /// 로그 레벨 (off, error, warn, info, debug)
    #[arg(short, long, default_value = "info")]
    log_level: String,

    /// 추적 프로그램 필터 (jupiter, raydium, 또는 all)
    #[arg(long, default_value = "all")]
    programs: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // 로거 설정
    tracing_subscriber::fmt()
        .with_max_level(parse_log_level(&args.log_level)?)
        .with_target(false)
        .with_thread_ids(false)
        .with_thread_names(false)
        .init();

    // 인자 검증
    if args.api_key.is_empty() {
        return Err(anyhow::anyhow!("API key is required"));
    }

    if args.wallets.is_empty() {
        return Err(anyhow::anyhow!("At least one wallet address is required"));
    }

    // 지갑 주소 유효성 검사
    for wallet in &args.wallets {
        if !is_valid_solana_address(wallet) {
            return Err(anyhow::anyhow!("Invalid Solana address: {}", wallet));
        }
    }

    info!("🚀 Starting wallet tracker for {} wallets", args.wallets.len());

    // WebSocket URL 생성
    let ws_url = format!("{}?api-key={}", "wss://atlas-mainnet.helius-rpc.com", args.api_key);

    // 프로그램 필터 설정
    let program_filters = parse_program_filters(&args.programs)?;

    // 메인 루프
    loop {
        if let Err(e) = track_wallets(&ws_url, &args.wallets, &program_filters, &args.output).await {
            error!("❌ Error: {}", e);
            warn!("🔄 Reconnecting in 5 seconds...");
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }
}

/// 지갑 주소 유효성 검사
fn is_valid_solana_address(address: &str) -> bool {
    address.len() == 44 && address.starts_with('7')
}

/// 로그 레벨 파싱
fn parse_log_level(level: &str) -> Result<tracing::Level> {
    match level {
        "off" => Ok(tracing::Level::ERROR),
        "error" => Ok(tracing::Level::ERROR),
        "warn" => Ok(tracing::Level::WARN),
        "info" => Ok(tracing::Level::INFO),
        "debug" => Ok(tracing::Level::DEBUG),
        _ => Ok(tracing::Level::INFO),
    }
}

/// 프로그램 필터 파싱
fn parse_program_filters(programs: &str) -> Result<Vec<String>> {
    match programs {
        "all" => Ok(vec![
            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4".to_string(), // Jupiter
            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8".to_string(), // Raydium AMM
        ]),
        "jupiter" => Ok(vec![
            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4".to_string(),
        ]),
        "raydium" => Ok(vec![
            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8".to_string(),
        ]),
        _ => Err(anyhow::anyhow!("Invalid programs filter: {}", programs)),
    }
}

/// 메인 추적 함수
async fn track_wallets(
    ws_url: &str,
    wallets: &[String],
    program_filters: &[String],
    output_format: &str,
) -> Result<()> {
    info!("🔌 Connecting to WebSocket...");

    // WebSocket 연결
    let (ws, _) = connect_async(ws_url).await?;
    let (mut sink, mut stream) = ws.split();

    // 구독 관리
    let mut subscriptions: HashMap<u64, String> = HashMap::new();
    let mut pending_subscriptions: HashMap<u64, String> = HashMap::new();

    // 지갑별로 구독
    for (i, wallet) in wallets.iter().enumerate() {
        let sub_id = (i + 1) as u64;

        let sub_request = json!({
            "jsonrpc": "2.0",
            "id": sub_id,
            "method": "logsSubscribe",
            "params": [
                { "mentions": [wallet.clone()] },
                { "commitment": "confirmed" }
            ]
        });

        sink.send(Message::Text(sub_request.to_string().into())).await?;
        pending_subscriptions.insert(sub_id, wallet.clone());

        info!("📡 Subscribed to: {}", &wallet[..8]);
    }

    info!("✅ Subscriptions sent, waiting for confirmations...");

    // 메시지 수신
    while let Some(msg) = stream.next().await {
        match msg? {
            Message::Text(text) => {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                    handle_message(val, &mut sink, &mut subscriptions, &mut pending_subscriptions, wallets, program_filters, output_format).await?;
                }
            }
            Message::Close(_) => {
                info!("🔌 Connection closed");
                break;
            }
            Message::Ping(data) => {
                sink.send(Message::Pong(data)).await?;
            }
            _ => {}
        }
    }

    Ok(())
}

/// 메시지 처리
async fn handle_message(
    val: serde_json::Value,
    sink: &mut futures_util::stream::SplitSink<tokio_tungstenite::WebSocketStream<hyper::Uri>, Message>,
    subscriptions: &mut HashMap<u64, String>,
    pending: &mut HashMap<u64, String>,
    wallets: &[String],
    program_filters: &[String],
    output_format: &str,
) -> Result<()> {
    // 구독 확인 응답
    if let (Some(sub_id), Some(req_id)) = (
        val["result"].as_u64(),
        val["id"].as_u64(),
    ) {
        if let Some(wallet) = pending.remove(&req_id) {
            subscriptions.insert(sub_id, wallet);
            info!("✅ Subscription confirmed for wallet: {}", &wallet[..8]);
        }
        return Ok(());
    }

    // 트랜잭션 알림
    if val["method"].as_str() == Some("logsNotification") {
        let sub_id = val["params"]["subscription"].as_u64().unwrap_or(0);
        let wallet = match subscriptions.get(&sub_id) {
            Some(w) => w.clone(),
            None => return Ok(()),
        };

        let tx_data = &val["params"]["result"]["value"];

        // 에러 트랜잭션 건너뛰기
        if !tx_data["err"].is_null() {
            return Ok(());
        }

        // 프로그램 필터링
        if let Some(program) = extract_program(tx_data) {
            if !program_filters.is_empty() && !program_filters.contains(&program) {
                return Ok(());
            }

            // 트랜잭션 출력
            output_transaction(&wallet, tx_data, &program, output_format).await;
        }
    }

    Ok(())
}

/// 프로그램 ID 추출
fn extract_program(tx_data: &serde_json::Value) -> Option<String> {
    if let Some(message) = tx_data.get("transaction")?.get("message") {
        if let Some(accounts) = message.get("accountKeys") {
            for account in accounts.as_array()? {
                if let Some(pubkey) = account.get("pubkey") {
                    if let Some(program) = pubkey.as_str() {
                        // 특정 프로그램 ID 매핑
                        let program_name = match program {
                            "JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4" => "Jupiter",
                            "675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8" => "Raydium",
                            _ => program,
                        };
                        return Some(program_name.to_string());
                    }
                }
            }
        }
    }
    None
}

/// 트랜잭션 출력
async fn output_transaction(wallet: &str, tx_data: &serde_json::Value, program: &str, format: &str) {
    let signature = tx_data["signature"].as_str().unwrap_or("unknown");
    let block = tx_data["slot"].as_u64().unwrap_or(0);
    let timestamp = tx_data["blockTime"].as_i64().map(|t|
        chrono::DateTime::from_timestamp(t, 0).unwrap_or_default()
    );
    let fee = tx_data["fee"].as_u64().unwrap_or(0);

    match format {
        "json" => {
            let output = json!({
                "timestamp": timestamp.map(|t| t.to_rfc3339()),
                "wallet": wallet,
                "signature": signature,
                "block": block,
                "program": program,
                "fee_lamports": fee,
            });
            println!("{}", serde_json::to_string(&output).unwrap());
        }
        "simple" => {
            let time_str = timestamp.map(|t| t.format("%H:%M:%S")).unwrap_or_else(|| "".into());
            println!(
                "[{}] {} | {} | Block: {} | {} | Fee: {} lamports",
                time_str,
                &wallet[..8],
                &signature[..8],
                block,
                program,
                fee
            );
        }
        _ => {}
    }
}