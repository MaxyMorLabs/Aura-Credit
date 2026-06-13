export interface CreditLine {
  borrower: string;
  credit_limit: string;
  utilized_amount: string;
  interest_rate_bps: number;
  last_update_timestamp: number;
  risk_score: number;
  status: 'Active' | 'Suspended' | 'Defaulted' | 'Closed';
}

export interface LiquididityPool {
  total_liquidity: string;
  utilization_rate: number;
  reserve_buffer: string;
}

export interface RiskScore {
  borrower: string;
  score: number;
  timestamp: number;
  confidence: number;
  max_limit: string;
  rate_bps: number;
}

export interface TransactionEvent {
  account: string;
  amount: string;
  type: string;
  time: Date;
}

export interface RiskMetrics {
  account: string;
  transaction_count: number;
  total_volume: string;
  repayment_velocity: number;
  last_activity: Date;
}