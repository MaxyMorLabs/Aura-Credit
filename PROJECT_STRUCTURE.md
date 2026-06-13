# Aura Credit - Project Structure

```
aura-contracts/
├── Cargo.toml              # Rust package manifest (Soroban)
├── src/
│   └── lib.rs              # Main smart contract with CreditLine, LiquidityPool, RiskParameters
└── tests/
    └── aura_credit.rs       # Unit tests for contract

aura-backend/
├── go.mod                  # Go module definition
├── main.go                 # HTTP server with Risk Engine API endpoints
├── horizon_listener.go     # Horizon API transaction streaming
├── risk_calculator.go      # Multi-factor risk scoring algorithm
├── oracle_interface.go       # Oracle communication to update contract state
└── migrations/
    └── schema.sql            # PostgreSQL schema for credit lines & history

aura-frontend/
├── package.json            # Node.js dependencies
├── vite.config.ts          # Vite configuration
├── tsconfig.json           # TypeScript configuration
├── index.html              # Main HTML entry point
├── src/
│   ├── main.tsx            # React entry point
│   ├── App.tsx             # Main router with Borrower/Lender views
│   ├── index.css           # Base styles
│   ├── components/
│   │   ├── BorrowerDashboard.tsx  # Credit metrics display & draw/repay actions
│   │   └── LenderPortal.tsx        # Liquidity pool statistics
│   ├── services/
│   │   └── risk.ts         # Risk Score API client
│   └── utils/
│       └── soroban.ts      # Soroban RPC client
└── public/

docker-compose.yml           # PostgreSQL, Redis, Backend, Frontend services
README.md                    # Project documentation
```