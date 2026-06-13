import React from 'react';
import { BrowserRouter as Router, Routes, Route, Link } from 'react-router-dom';
import { BorrowerDashboard } from './components/BorrowerDashboard';
import { LenderPortal } from './components/LenderPortal';

function App() {
  return (
    <Router>
      <div className="app">
        <nav>
          <ul>
            <li><Link to="/">Borrower Dashboard</Link></li>
            <li><Link to="/lender">Lender Portal</Link></li>
          </ul>
        </nav>
        
        <Routes>
          <Route path="/" element={<BorrowerDashboard />} />
          <Route path="/lender" element={<LenderPortal />} />
        </Routes>
      </div>
    </Router>
  );
}

export default App;