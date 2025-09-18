use axum::{
    extract::State,
    response::{Html, Json, IntoResponse},
    routing::get,
    Router,
};
use serde::Serialize;
use sqlx::sqlite::SqlitePool;
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::time::{sleep, Duration};
use anyhow::Result;
use ordered_float::OrderedFloat;

#[derive(Debug, Clone)]
struct AppState {
    db_pool: SqlitePool,
    opportunities: Arc<Mutex<Vec<ArbOpportunity>>>,
}

#[derive(Debug, Clone, Serialize)]
struct ArbOpportunity {
    dex_buy: String,
    dex_sell: String,
    buy_price: OrderedFloat<f64>,
    sell_price: OrderedFloat<f64>,
    profit: OrderedFloat<f64>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let db_pool = SqlitePool::connect("sqlite:arb.db").await?;

    // ✅ Ensure table exists
    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS opportunities (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            dex_buy TEXT NOT NULL,
            dex_sell TEXT NOT NULL,
            buy_price REAL NOT NULL,
            sell_price REAL NOT NULL,
            profit REAL NOT NULL
        )"
    )
    .execute(&db_pool)
    .await?;

    let opportunities = Arc::new(Mutex::new(Vec::new()));
    let app_state = AppState {
        db_pool,
        opportunities: opportunities.clone(),
    };

    // ✅ Background loop for arbitrage
    tokio::spawn({
        let app_state = app_state.clone();
        async move {
            loop {
                if let Err(e) = check_arbitrage(&app_state).await {
                    eprintln!("Error checking arbitrage: {:?}", e);
                }
                sleep(Duration::from_secs(5)).await;
            }
        }
    });

    // ✅ Build routes
    let app = Router::new()
        .route("/", get(root))
        .route("/opportunities", get(get_opportunities))
        .route("/opportunities/html", get(get_opportunities_html))
        .route("/opportunities/graph", get(get_opportunities_graph)) // <-- New graph endpoint
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8000));
    println!("✅ Backend running at http://{}", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;

    Ok(())
}

// ✅ Root page
async fn root() -> impl IntoResponse {
    Html(r#"
        <html>
            <head>
                <title>Polygon Arbitrage Bot</title>
                <style>
                    body { font-family: Arial, sans-serif; background: #f4f4f4; text-align: center; padding: 50px; }
                    h1 { color: #333; }
                    a { display: block; margin: 10px; font-size: 18px; color: #4CAF50; text-decoration: none; }
                    a:hover { text-decoration: underline; }
                </style>
            </head>
            <body>
                <h1>🚀 Polygon Arbitrage Backend</h1>
                <p>Available endpoints:</p>
                <a href="/opportunities">/opportunities (JSON)</a>
                <a href="/opportunities/html">/opportunities/html (HTML Table)</a>
                <a href="/opportunities/graph">/opportunities/graph (Graph View)</a>
            </body>
        </html>
    "#.to_string())
}

// ✅ Helper to fetch opportunities
async fn fetch_opportunities(db_pool: &SqlitePool) -> Vec<ArbOpportunity> {
    sqlx::query!(
        "SELECT dex_buy, dex_sell, buy_price, sell_price, profit FROM opportunities ORDER BY id DESC"
    )
    .fetch_all(db_pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|r| ArbOpportunity {
        dex_buy: r.dex_buy,
        dex_sell: r.dex_sell,
        buy_price: r.buy_price.into(),
        sell_price: r.sell_price.into(),
        profit: r.profit.into(),
    })
    .collect()
}

// ✅ JSON endpoint
async fn get_opportunities(State(state): State<AppState>) -> Json<Vec<ArbOpportunity>> {
    Json(fetch_opportunities(&state.db_pool).await)
}

// ✅ HTML table endpoint
async fn get_opportunities_html(State(state): State<AppState>) -> Html<String> {
    let recs = fetch_opportunities(&state.db_pool).await;

    let mut table_rows = String::new();
    for r in recs {
        table_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{:.2}</td><td>{:.2}</td><td>{:.2}</td></tr>",
            r.dex_buy, r.dex_sell, r.buy_price, r.sell_price, r.profit
        ));
    }

    let html = format!(
        r#"
        <html>
            <head>
                <title>Polygon Arbitrage Opportunities</title>
                <meta http-equiv="refresh" content="3">
                <style>
                    body {{ font-family: Arial, sans-serif; background: #f9f9f9; }}
                    h1 {{ text-align: center; }}
                    table {{ margin: auto; border-collapse: collapse; width: 80%; }}
                    th, td {{ border: 1px solid #ddd; padding: 8px; text-align: center; }}
                    th {{ background: #4CAF50; color: white; }}
                    tr:nth-child(even) {{ background: #f2f2f2; }}
                </style>
            </head>
            <body>
                <h1>Polygon Arbitrage Opportunities</h1>
                <table>
                    <tr>
                        <th>DEX Buy</th>
                        <th>DEX Sell</th>
                        <th>Buy Price</th>
                        <th>Sell Price</th>
                        <th>Profit</th>
                    </tr>
                    {}
                </table>
            </body>
        </html>
        "#,
        table_rows
    );

    Html(html)
}

// ✅ Graph endpoint (Plotly.js)
async fn get_opportunities_graph(State(state): State<AppState>) -> Html<String> {
    let recs = fetch_opportunities(&state.db_pool).await;

    let pairs: Vec<String> = recs.iter()
        .map(|r| format!("{} → {}", r.dex_buy, r.dex_sell))
        .collect();
    let profits: Vec<f64> = recs.iter().map(|r| r.profit.0).collect();

    let html = format!(
        r#"
        <html>
            <head>
                <title>Polygon Arbitrage Graph</title>
                <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
            </head>
            <body>
                <h1 style="text-align:center;">Polygon Arbitrage Opportunities (Graph)</h1>
                <div id="chart" style="width:90%;height:600px;margin:auto;"></div>
                <script>
                    var data = [{{
                        x: {pairs:?},
                        y: {profits:?},
                        type: 'bar',
                        marker: {{ color: 'green' }}
                    }}];

                    var layout = {{
                        title: 'Arbitrage Profit Opportunities',
                        xaxis: {{ title: 'Trade Path (Buy → Sell)' }},
                        yaxis: {{ title: 'Profit (USD)' }}
                    }};

                    Plotly.newPlot('chart', data, layout);
                </script>
            </body>
        </html>
        "#
    );

    Html(html)
}

// ✅ Arbitrage checker simulation
async fn check_arbitrage(state: &AppState) -> Result<()> {
    let token_a_price_uniswap = 1590.0;
    let token_a_price_quickswap = 1602.0;
    let trade_size = 1.0;
    let gas_cost = 0.0;

    let profit = (token_a_price_quickswap - token_a_price_uniswap) * trade_size - gas_cost;

    if profit > 0.0 {
        let arb = ArbOpportunity {
            dex_buy: "Uniswap".to_string(),
            dex_sell: "QuickSwap".to_string(),
            buy_price: token_a_price_uniswap.into(),
            sell_price: token_a_price_quickswap.into(),
            profit: profit.into(),
        };

        let last = sqlx::query!(
            "SELECT dex_buy, dex_sell, buy_price, sell_price, profit 
             FROM opportunities 
             ORDER BY id DESC LIMIT 1"
        )
        .fetch_optional(&state.db_pool)
        .await?;

        let is_new = match last {
            Some(r) => r.buy_price != arb.buy_price.0 
                    || r.sell_price != arb.sell_price.0 
                    || r.profit != arb.profit.0,
            None => true,
        };

        if is_new {
            println!("💰 Detected NEW arbitrage: {:?}", arb);

            sqlx::query!(
                "INSERT INTO opportunities (dex_buy, dex_sell, buy_price, sell_price, profit) 
                 VALUES (?, ?, ?, ?, ?)",
                arb.dex_buy,
                arb.dex_sell,
                arb.buy_price.0,
                arb.sell_price.0,
                arb.profit.0
            )
            .execute(&state.db_pool)
            .await?;

            state.opportunities.lock().unwrap().push(arb);
        }
    }

    Ok(())
}
