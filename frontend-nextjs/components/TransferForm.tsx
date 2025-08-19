
import React, { useState } from 'react';

export default function TransferForm() {
  const [to, setTo] = useState('');
  const [amount, setAmount] = useState('0');

  const submit = async (e) => {
    e.preventDefault();
    alert('This is a demo. Integrate wallet and program RPC here.');
  };

  return (
    <form onSubmit={submit} style={{ maxWidth: 520 }}>
      <label>Recipient pubkey</label><br/>
      <input value={to} onChange={(e)=>setTo(e.target.value)} style={{ width: '100%', padding: 8, marginBottom: 8 }} />
      <label>Amount</label><br/>
      <input value={amount} onChange={(e)=>setAmount(e.target.value)} style={{ width: '100%', padding: 8, marginBottom: 12 }} />
      <button type="submit" style={{ padding: '8px 16px' }}>Send (demo)</button>
    </form>
  )
}
