import React, { useState, useEffect } from 'react';
import { Server, TransactionBuilder, Networks, Keypair, Contract } from 'stellar-sdk';

interface CreditLine {
  borrower: string;
  credit_limit: string;
  utilized_amount: string;
  interest_rate_bps: number;
  last_update_timestamp: number;
  risk_score: number;
  status: string;
}

interface LiquidityPool {
  total_liquidity: string;
  utilization_rate: number;
  reserve_buffer: string;
}

export function BorrowerDashboard() {
  const [creditLine, setCreditLine] = useState<CreditLine | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    fetchCreditLine();
  }, []);

  const fetchCreditLine = async () => {
    // Would connect to Soroban RPC in production
    setLoading(false);
  };

  const drawCredit = async (amount: string) => {
    // Soroban contract call to draw credit
    console.log('Drawing credit:', amount);
  };

  const repayCredit = async (amount: string) => {
    // Soroban contract call to repay credit
    console.log('Repaying credit:', amount);
  };

  if (loading) return <div>Loading...</div>;

  return (
    <div className="dashboard">
      <h1>Borrower Dashboard</h1>
      {creditLine && (
        <div className="credit-info">
          <p>Credit Limit: {creditLine.credit_limit}</p>
          <p>Utilized Amount: {creditLine.utilized_amount}</p>
          <p>Interest Rate: {creditLine.interest_rate_bps} bps</p>
          <p>Risk Score: {creditLine.risk_score}</p>
          <p>Status: {creditLine.status}</p>
        </div>
      )}
      <div className="actions">
        <button onClick={() => drawCredit('100')}>Draw Credit</button>
        <button onClick={() => repayCredit('100')}>Repay Credit</button>
      </div>
    </div>
  );
}