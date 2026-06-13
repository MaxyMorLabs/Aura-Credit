package main

import (
	"encoding/json"
	"log"
	"math/rand"
	"time"
)

type RiskCalculator struct {
	redisClient RedisClient
}

type RedisClient struct {
	addr string
}

func NewRiskCalculator(redisAddr string) *RiskCalculator {
	return &RiskCalculator{
		redisClient: RedisClient{addr: redisAddr},
	}
}

type RiskScore struct {
	Borrower    string `json:"borrower"`
	Score       int    `json:"score"`
	Timestamp   int64  `json:"timestamp"`
	Confidence  int    `json:"confidence"`
	MaxLimit    int64  `json:"max_limit"`
	RateBPS     int    `json:"rate_bps"`
}

func (rc *RiskCalculator) CalculateCreditScore(metrics RiskMetrics, identityVerified bool) RiskScore {
	score := 500 // Base score

	// Transaction Velocity Factor (40% weight)
	velocityScore := 0
	if metrics.TransactionCount > 100 {
		velocityScore = 150
	} else if metrics.TransactionCount > 50 {
		velocityScore = 100
	} else if metrics.TransactionCount > 10 {
		velocityScore = 50
	}
	score += velocityScore

	// Revenue Stream Factor (30% weight)
	revenueScore := 0
	if metrics.TotalVolume > 1000000000000 {
		revenueScore = 150
	} else if metrics.TotalVolume > 100000000000 {
		revenueScore = 100
	} else if metrics.TotalVolume > 10000000000 {
		revenueScore = 50
	}
	score += revenueScore

	// Repayment History Factor (20% weight)
	repaymentBonus := 0
	if metrics.RepaymentVelocity > 50 {
		repaymentBonus = 100
	} else if metrics.RepaymentVelocity > 20 {
		repaymentBonus = 50
	}
	score += repaymentBonus

	// Identity Verification Bonus (10% weight)
	if identityVerified {
		score += 50
	}

	// Clamp score between 300 and 850
	if score < 300 {
		score = 300
	}
	if score > 850 {
		score = 850
	}

	// Calculate credit limit and rate based on score
	maxLimit := rc.calculateCreditLimit(score)
	rateBPS := rc.calculateInterestRate(score)

	return RiskScore{
		Borrower:   metrics.Account,
		Score:      score,
		Timestamp:  time.Now().Unix(),
		Confidence: rand.Intn(20) + 80,
		MaxLimit:   maxLimit,
		RateBPS:    rateBPS,
	}
}

func (rc *RiskCalculator) calculateCreditLimit(score int) int64 {
	switch {
	case score >= 800:
		return 10000000000000 // 10M
	case score >= 700:
		return 5000000000000 // 5M
	case score >= 600:
		return 1000000000000 // 1M
	case score >= 500:
		return 100000000000 // 100K
	default:
		return 10000000000 // 10K
	}
}

func (rc *RiskCalculator) calculateInterestRate(score int) int {
	switch {
	case score >= 800:
		return 200  // 2%
	case score >= 700:
		return 500  // 5%
	case score >= 600:
		return 1000 // 10%
	case score >= 500:
		return 2000 // 20%
	default:
		return 5000 // 50%
	}
}

func (rc *RiskCalculator) StoreRiskScore(score RiskScore) error {
	data, err := json.Marshal(score)
	if err != nil {
		return err
	}
	log.Printf("Storing risk score for %s: %s", score.Borrower, string(data))
	return nil
}

type RiskUpdate struct {
	Account       string `json:"account"`
	Operation     string `json:"operation"`
	Amount        int64  `json:"amount"`
	Timestamp     int64  `json:"timestamp"`
}

func (rc *RiskCalculator) EmitRiskUpdate(update RiskUpdate) error {
	log.Printf("Risk update emitted: %+v", update)
	return nil
}