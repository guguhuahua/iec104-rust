# IEC 104 Collector

Rust implementation of IEC 60870-5-104 protocol data collector service.

## Build

```bash
cargo build --release
```

## Run

```bash
# With environment variables
export KAFKA_BROKERS="kafka:9092"
export TAOS_DSN="taos://user:pass@host:6030/db"
export REDIS_URL="redis://localhost:6379/0"
cargo run --release

# Or with config file
cargo run --release
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `NODE_NAME` | Service node identifier |
| `KAFKA_BROKERS` | Kafka broker addresses |
| `KAFKA_GROUP_ID` | Consumer group ID |
| `KAFKA_CONFIG_TOPIC` | Configuration topic |
| `KAFKA_DATA_TOPIC_PREFIX` | Data forwarding topic prefix |
| `KAFKA_ENABLE_DATA_FORWARD` | Enable Kafka data forwarding |
| `TAOS_DSN` | TDengine connection string |
| `TAOS_DB_5S` | 5-second database |
| `TAOS_DB_1M` | 1-minute database |
| `TAOS_DB_10M` | 10-minute database |
| `TAOS_DB_15M` | 15-minute database |
| `REDIS_URL` | Redis connection URL |

## Architecture

```
├── src/
│   ├── main.rs              # Entry point
│   ├── lib.rs               # Library root
│   ├── config.rs            # Configuration management
│   ├── protocol/            # IEC 104 protocol implementation
│   │   ├── types/           # Protocol type definitions
│   │   ├── codec.rs         # Frame encoder/decoder
│   │   ├── session.rs       # Session state management
│   │   └── parser.rs        # ASDU parser
│   ├── connection/          # TCP connection management
│   ├── storage/             # TDengine storage
│   ├── messaging/           # Kafka/Redis integration
│   └── service/             # Main collector service
└── config/
    └── default.toml         # Default configuration
```