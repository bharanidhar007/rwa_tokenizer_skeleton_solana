
import { AnchorProvider } from '@project-serum/anchor';
import { Connection } from '@solana/web3.js';

export function getProvider(wallet, network = 'http://127.0.0.1:8899') {
  const connection = new Connection(network, 'processed');
  const provider = new AnchorProvider(connection, wallet, AnchorProvider.defaultOptions());
  return provider;
}
