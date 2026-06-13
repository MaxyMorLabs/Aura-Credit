import axios from 'axios';

export class RiskScoreAPI {
  private baseURL: string;

  constructor(baseURL: string = 'http://localhost:8080') {
    this.baseURL = baseURL;
  }

  async getRiskScore(account: string): Promise<{ score: number; confidence: number }> {
    const response = await axios.get(`${this.baseURL}/risk/${account}`);
    return response.data;
  }

  async submitRevenueAttestation(account: string, data: any) {
    const response = await axios.post(`${this.baseURL}/attestation/${account}`, data);
    return response.data;
  }

  async getCreditRecommendations(account: string): Promise<string[]> {
    const response = await axios.get(`${this.baseURL}/recommendations/${account}`);
    return response.data.suggestions || [];
  }
}