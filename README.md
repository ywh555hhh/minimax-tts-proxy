# MiniMax TTS Proxy

OpenAI-compatible TTS proxy server written in Rust. Converts OpenAI TTS API requests to MiniMax TTS API format.

## Features

- 🚀 **OpenAI Compatible**: Drop-in replacement for OpenAI TTS API
- 🦀 **Rust Powered**: ~3.5MB static binary, minimal memory footprint
- 🎤 **9+ Chinese Voices**: mature, cute, tsundere, and more
- ⚡ **Async**: Built on axum + tokio for high performance
- 🔧 **Simple Config**: Environment variables only

## Quick Start

### Prerequisites

- Rust 1.70+ (for building)
- MiniMax API credentials

### Build

```bash
cargo build --release
```

### Run

```bash
export MINIMAX_API_KEY="your-api-key"
export MINIMAX_GROUP_ID="your-group-id"
export PORT=3900  # optional, default 3900

./target/release/minimax-tts-proxy
```

## API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Health check |
| `/v1/voices` | GET | List available voices |
| `/v1/audio/speech` | POST | TTS synthesis (OpenAI compatible) |

## Voices

| ID | Name | Description |
|----|------|-------------|
| `mature` | 成熟御姐 | Mature, elegant woman |
| `diadia` | 嗲嗲学妹 | Cute, younger sister |
| `qiaopi` | 俏皮萌妹 | Playful, cute |
| `wumei` | 妩媚御姐 | Charming, seductive |
| `arrogant` | 傲娇小姐 | Tsundere |
| `crisp` | 清脆女孩 | Crisp, clear |
| `soft` | 温柔女孩 | Soft, gentle |
| `presenter_male` | 男性主持 | Male presenter |
| `narrator` | 讲述者 | Narrator |

## Usage Examples

### Health Check

```bash
curl http://localhost:3900/health
# Returns: OK
```

### TTS Synthesis

```bash
curl -X POST http://localhost:3900/v1/audio/speech \
  -H "Content-Type: application/json" \
  -d '{"input":"你好世界","voice":"mature"}' \
  -o output.mp3
```

### With OpenAI SDK

```javascript
import OpenAI from "openai";

const openai = new OpenAI({
  baseURL: "http://localhost:3900/v1",
  apiKey: "sk-minimax-proxy",  // any non-empty string works
});

const response = await openai.audio.speech.create({
  model: "tts-1",
  voice: "mature",
  input: "你好，我是AI助手。",
});

const buffer = Buffer.from(await response.arrayBuffer());
```

### With OpenClaw

Add to your OpenClaw configuration:

```env
OPENAI_TTS_BASE_URL=http://localhost:3900/v1
OPENAI_API_KEY=sk-minimax-proxy
```

## Configuration

| Environment Variable | Required | Default | Description |
|---------------------|----------|---------|-------------|
| `MINIMAX_API_KEY` | ✅ | - | MiniMax API Key (sk-api-...) |
| `MINIMAX_GROUP_ID` | ✅ | - | MiniMax Group ID |
| `PORT` | ❌ | 3900 | Server port |
| `HOST` | ❌ | 0.0.0.0 | Server bind address |

## Deployment

### systemd (Linux)

Create `/etc/systemd/system/minimax-tts-proxy.service`:

```ini
[Unit]
Description=MiniMax TTS Proxy
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=/root/minimax-tts-proxy
Environment="MINIMAX_API_KEY=your-api-key"
Environment="MINIMAX_GROUP_ID=your-group-id"
Environment="PORT=3900"
ExecStart=/root/minimax-tts-proxy/target/release/minimax-tts-proxy
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
```

```bash
systemctl daemon-reload
systemctl enable minimax-tts-proxy
systemctl start minimax-tts-proxy
```

### Docker

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/minimax-tts-proxy /usr/local/bin/
CMD ["minimax-tts-proxy"]
```

```bash
docker build -t minimax-tts-proxy .
docker run -p 3900:3900 \
  -e MINIMAX_API_KEY=your-key \
  -e MINIMAX_GROUP_ID=your-group-id \
  minimax-tts-proxy
```

## Architecture

```
Client (OpenAI SDK)
    │
    ▼ POST /v1/audio/speech {"input": "...", "voice": "mature"}
┌─────────────────────────────────────┐
│   MiniMax TTS Proxy (Rust)          │
│   - Voice mapping                   │
│   - OpenAI format conversion        │
└─────────────────────────────────────┘
    │
    ▼ POST https://api.minimax.chat/v1/t2a_v2
┌─────────────────────────────────────┐
│   MiniMax API                       │
│   Returns: {"data":{"audio":"hex"}} │
└─────────────────────────────────────┘
    │
    ▼ hex decode → MP3 bytes
Client
```

## Pricing

MiniMax TTS pricing (CNY):

| Model | Price |
|-------|-------|
| speech-02-turbo | ¥2 / 10,000 characters |
| speech-02-hd | ¥3.5 / 10,000 characters |

Note: 1 Chinese character = 2 characters billed

## License

MIT
