
import Head from 'next/head'
import TransferForm from '../components/TransferForm'

export default function Home() {
  return (
    <div style={{ padding: 24, fontFamily: 'Arial, sans-serif' }}>
      <Head><title>RWA Tokenizer — Demo</title></Head>
      <h1>RWA Tokenizer</h1>
      <p>Demo frontend for anchor program + compliance service.</p>
      <TransferForm />
    </div>
  )
}
