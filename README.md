# Polygon Arbitrage Bot 🚀

A high-performance Rust backend service that monitors and identifies arbitrage opportunities across decentralized exchanges (DEXs) on the Polygon network.

## 📋 Overview

This bot continuously scans price differences between different DEXs (like Uniswap and QuickSwap) and identifies profitable arbitrage opportunities. It provides real-time data through a web API with multiple visualization options.

## ✨ Features

- **Real-time Arbitrage Detection**: Continuously monitors price differences between DEXs
- **SQLite Database**: Stores historical arbitrage opportunities
- **Web API**: Multiple endpoints for data access
- **Interactive Dashboard**: HTML table and graph visualizations
- **High Performance**: Built with Rust and Axum for optimal performance
- **Auto-refresh**: Real-time updates every 3 seconds

## 🛠️ Tech Stack

- **Backend**: Rust with Axum web framework
- **Database**: SQLite with SQLx
- **Visualization**: Plotly.js for interactive graphs
- **Async Runtime**: Tokio
- **Serialization**: Serde

## �� Project Structure

```
polygon-arb-bot/
├── backend/
│   ├── src/
│   │   └── main.rs          # Main application code
│   ├── migrations/
│   │   └── 20250917150209_create_opportunities.sql
│   ├── Cargo.toml           # Dependencies
│   └── arb.db              # SQLite database
└── README.md
```

## 🚀 Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd polygon-arb-bot
```

2. Navigate to the backend directory:
```bash
cd backend
```

3. Install dependencies:
```bash
cargo build
```

4. Run the application:
```bash
cargo run
```

The server will start on `http://127.0.0.1:8000`
<img width="1437" height="556" alt="Screenshot 2025-09-18 at 2 22 52 PM" src="https://github.com/user-attachments/assets/8a7115be-f346-468f-a5f9-15fa82c43160" />

Get arbitrage opportunities as JSON `http://127.0.0.1:8000/opportunities`
<img width="1438" height="860" alt="Screenshot 2025-09-18 at 2 23 22 PM" src="https://github.com/user-attachments/assets/9086c369-dcb4-473c-9d86-d7823b1a8148" />

Get opportunities in HTML table format `http://127.0.0.1:8000/opportunities/html`
<img width="1440" height="861" alt="Screenshot 2025-09-18 at 2 23 38 PM" src="https://github.com/user-attachments/assets/6dcb3370-6af4-400d-822c-e63f0db38553" />

Interactive graph visualization `http://127.0.0.1:8000/opportunities/graph`
<img width="1439" height="853" alt="Screenshot 2025-09-18 at 2 23 48 PM" src="https://github.com/user-attachments/assets/23c8162f-c83a-45fa-85e5-df204903f3d7" />

## 📊 API Endpoints

### Available Routes

| Endpoint | Description | Response Type |
|----------|-------------|---------------|
| `/` | Home page with navigation links | HTML |
| `/opportunities` | Get arbitrage opportunities as JSON | JSON |
| `/opportunities/html` | Get opportunities in HTML table format | HTML |
| `/opportunities/graph` | Interactive graph visualization | HTML |

### Example API Response

```json
[
  {
    "dex_buy": "Uniswap",
    "dex_sell": "QuickSwap", 
    "buy_price": 1590.0,
    "sell_price": 1602.0,
    "profit": 12.0
  }
]
```

## 🗄️ Database Schema

The `opportunities` table stores arbitrage data:

```sql
CREATE TABLE opportunities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    dex_buy TEXT NOT NULL,
    dex_sell TEXT NOT NULL,
    buy_price REAL NOT NULL,
    sell_price REAL NOT NULL,
    profit REAL NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

## 🔧 Configuration

The bot currently uses simulated data for demonstration:

- **Token A Price (Uniswap)**: $1590
- **Token A Price (QuickSwap)**: $1602
- **Trade Size**: 1.0
- **Gas Cost**: $0 (simulated)
- **Check Interval**: 5 seconds

## 📈 How It Works

1. **Price Monitoring**: The bot continuously checks prices across different DEXs
2. **Arbitrage Calculation**: Calculates potential profit: `(sell_price - buy_price) * trade_size - gas_cost`
3. **Opportunity Detection**: Identifies profitable opportunities (> $0 profit)
4. **Data Storage**: Stores new opportunities in the database
5. **API Serving**: Provides real-time data through web endpoints

## 🎯 Usage Examples

### View Opportunities in Browser

1. Open `http://127.0.0.1:8000` in your browser
2. Click on any of the available endpoints:
   - **JSON**: Raw data for programmatic access
   - **HTML Table**: Formatted table view
   - **Graph**: Interactive bar chart

### Programmatic Access

```bash
# Get JSON data
curl http://127.0.0.1:8000/opportunities

# Get HTML table
curl http://127.0.0.1:8000/opportunities/html

# Get HTML table
curl http://127.0.0.1:8000/opportunities/graph
```


## 🔮 Future Enhancements

- [ ] Real DEX integration (Uniswap, QuickSwap APIs)
- [ ] Multiple token pair support
- [ ] Automated trading execution
- [ ] Gas price optimization
- [ ] Risk management features
- [ ] WebSocket real-time updates
- [ ] Advanced analytics and reporting

## ⚠️ Disclaimer

The current implementation uses simulated data. For production use, you would need to:

- Integrate with real DEX APIs
- Implement proper error handling
- Add comprehensive testing
- Consider gas costs and slippage
- Implement proper security measures


