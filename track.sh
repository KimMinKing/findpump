#!/bin/bash

# wallet-tracker 실행 스크립트

# 환경 변수 설정 (필요한 경우)
# export HELIUS_API_KEY="your_api_key_here"

# 기본값 설정
API_KEY=${HELIUS_API_KEY}
WALLETS=""
PROGRAMS="all"
OUTPUT="simple"
LOG_LEVEL="info"

# 명령줄 인자 파싱
while [[ $# -gt 0 ]]; do
    case $1 in
        -k|--api-key)
            API_KEY="$2"
            shift 2
            ;;
        -w|--wallet)
            WALLETS="$WALLETS $2"
            shift 2
            ;;
        --programs)
            PROGRAMS="$2"
            shift 2
            ;;
        --output)
            OUTPUT="$2"
            shift 2
            ;;
        --log-level)
            LOG_LEVEL="$2"
            shift 2
            ;;
        -h|--help)
            echo "Usage: $0 [options]"
            echo "Options:"
            echo "  -k, --api-key KEY     Helius API key (required)"
            echo "  -w, --wallet ADDR     Wallet address(es)"
            echo "  --programs TYPE       Filter: jupiter, raydium, all"
            echo "  --output FORMAT       Output: json, simple"
            echo "  --log-level LEVEL     Log level: error, warn, info, debug"
            echo "  -h, --help            Show this help"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# 필수 인자 확인
if [[ -z "$API_KEY" ]]; then
    echo "Error: API key is required"
    echo "Set HELIUS_API_KEY environment variable or use -k option"
    exit 1
fi

if [[ -z "$WALLETS" ]]; then
    echo "Error: At least one wallet address is required"
    echo "Use -w option to specify wallet address(es)"
    exit 1
fi

# cargo 명령 생성
CMD="cargo run -- --api-key \"$API_KEY\" --programs \"$PROGRAMS\" --output \"$OUTPUT\" --log-level \"$LOG_LEVEL\""

# 지갑 주소 추가
for wallet in $WALLETS; do
    CMD="$CMD --wallet \"$wallet\""
done

# 실행
echo "🚀 Starting wallet tracker..."
echo "API Key: ${API_KEY:0:8}..."
echo "Wallets: $WALLETS"
echo "Programs: $PROGRAMS"
echo "Output: $OUTPUT"
echo ""

eval $CMD