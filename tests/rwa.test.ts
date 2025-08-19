
import * as anchor from '@project-serum/anchor';
import { Program } from '@project-serum/anchor';
import { createMint, getOrCreateAssociatedTokenAccount, mintTo } from '@solana/spl-token';
import { Keypair } from '@solana/web3.js';
import assert from 'assert';

describe('rwa-tokenizer full flows (local)', () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.AnchorProvider.env();
  const program = anchor.workspace.RwaTokenizer as Program;

  it('init asset + mint fractions (placeholder)', async () => {
    const payer = provider.wallet.payer as Keypair;
    const mint = await createMint(provider.connection, payer, payer.publicKey, null, 0);
    const ata = await getOrCreateAssociatedTokenAccount(provider.connection, payer, mint, payer.publicKey);
    await mintTo(provider.connection, payer, mint, ata.address, payer, 1000);
    const acct = await provider.connection.getTokenAccountBalance(ata.address);
    assert.strictEqual(acct.value.uiAmount, 1000);
  });
});
