import React, { useState, useEffect } from 'react';

interface LiquidityStats {
  total_liquidity: string;
  utilization_rate: number;
  reserve_buffer: string;
  default_frequency: number;
}

interface PoolMetrics {
  total_supplied: string;
  total_borrowed: string;
  average_rate: number;
}

export function LenderPortal() {
  const [liquidityStats, setLiquidityStats] = useState<LiquidityStats | null>(null);
  const [poolMetrics, setPoolMetrics] = useState<PoolMetrics | null>(null);

  useEffect(() => {
    fetchPoolData();
  }, []);

  const fetchPoolData = async () => {
    // Would fetch from backend API
    setLiquidityStats({
      total_liquidity: '1000000000',
      utilization_rate: 45,
      reserve_buffer: '550000000',
      default_frequency: 2.3
    });
    setPoolMetrics({
      total_supplied: '1000000000',
      total_borrowed: '450000000',
      average_rate: 850
    });
  };

  const supplyLiquidity = async (amount: string) => {
    // Call Soroban contract to supply liquidity
    console.log('Supplying liquidity:', amount);
  };

  return (
    <div className="lender-portal">
      <h1>Lender Portal</h1>
      
      <section className="liquidity-stats">
        <h2>Protocol Statistics</h2>
        {liquidityStats && (
          <div>
            <p>Total Liquidity: {liquidityStats.total_liquidity}</p>
            <p>Utilization Rate: {liquidityStats.utilization_rate}%</p>
            <p>Reserve Buffer: {liquidityStats.reserve_buffer}</p>
            <p>Default Frequency: {liquidityStats.default_frequency}%</p>
          </div>
        )}
      </section>

      <section className="pool-metrics">
        <h2>Pool Metrics</h2>
        {poolMetrics && (
          <div>
            <p>Total Supplied: {poolMetrics.total_supplied}</p>
            <p>Total Borrowed: {poolMetrics.total_borrowed}</p>
            <p>Average Rate: {poolMetrics.average_rate} bps</p>
          </div>
        )}
      </section>

      <section className="actions">
        <h2>Supply Liquidity</h2>
        <button onClick={() => supplyLiquidity('1000')}>Supply 1000 XLM</button>
      </section>
    </div>
  );
}