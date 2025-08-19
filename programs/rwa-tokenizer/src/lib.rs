
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, MintTo, Burn};
use solana_program::program::invoke;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod rwa_tokenizer {
    use super::*;

    pub fn initialize_asset(
        ctx: Context<InitializeAsset>,
        asset_id: String,
        decimals: u8,
        bump: u8,
    ) -> Result<()> {
        let asset = &mut ctx.accounts.asset;
        asset.owner = *ctx.accounts.owner.key;
        asset.asset_id = asset_id;
        asset.fraction_mint = *ctx.accounts.fraction_mint.to_account_info().key;
        asset.bump = bump;
        asset.decimals = decimals;
        Ok(())
    }

    pub fn mint_fractions(ctx: Context<MintFractions>, amount: u64) -> Result<()> {
        require_keys_eq!(ctx.accounts.asset.owner, ctx.accounts.authority.key(), RwaError::Unauthorized);

        let cpi_accounts = MintTo {
            mint: ctx.accounts.fraction_mint.to_account_info(),
            to: ctx.accounts.destination.to_account_info(),
            authority: ctx.accounts.program_authority.to_account_info(),
        };
        let seeds = &[b"authority", &[ctx.accounts.asset.bump]];
        let signer = &[&seeds[..]];
        let cpi_ctx = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), cpi_accounts, signer);
        token::mint_to(cpi_ctx, amount)?;
        Ok(())
    }

    pub fn burn_fractions(ctx: Context<BurnFractions>, amount: u64) -> Result<()> {
        require_keys_eq!(ctx.accounts.asset.owner, ctx.accounts.authority.key(), RwaError::Unauthorized);

        let cpi_accounts = Burn {
            mint: ctx.accounts.fraction_mint.to_account_info(),
            from: ctx.accounts.from.to_account_info(),
            authority: ctx.accounts.program_authority.to_account_info(),
        };
        let seeds = &[b"authority", &[ctx.accounts.asset.bump]];
        let signer = &[&seeds[..]];
        let cpi_ctx = CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), cpi_accounts, signer);
        token::burn(cpi_ctx, amount)?;
        Ok(())
    }

    pub fn transfer_with_compliance(
        ctx: Context<TransferWithCompliance>,
        amount: u64,
        compliance_pubkey: Pubkey,
        signature: Vec<u8>,
        message: Vec<u8>,
    ) -> Result<()> {
        // Verify signature via ed25519 syscall
        let instruction = solana_program::ed25519_instruction::new_ed25519_instruction(
            &signature,
            &compliance_pubkey.to_bytes(),
            &message,
        );

        // In production, pass proper account infos required by the ed25519 syscall.
        // Here we call invoke with empty accounts to illustrate flow; tests must supply correct accounts.
        invoke(&instruction, &[]).map_err(|_| error!(RwaError::ComplianceFailure))?;

        // perform token transfer
        let cpi_accounts = Transfer {
            from: ctx.accounts.from.to_account_info(),
            to: ctx.accounts.to.to_account_info(),
            authority: ctx.accounts.from_authority.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;
        Ok(())
    }
}

#[account]
pub struct Asset {
    pub owner: Pubkey,
    pub asset_id: String,
    pub fraction_mint: Pubkey,
    pub bump: u8,
    pub decimals: u8,
}

#[derive(Accounts)]
pub struct InitializeAsset<'info> {
    #[account(init, payer = owner, space = 8 + 32 + 4 + 128 + 32 + 1 + 1)]
    pub asset: Account<'info, Asset>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(init, payer = owner, mint::decimals = 0, mint::authority = program_authority)]
    pub fraction_mint: Account<'info, Mint>,
    /// CHECK: PDA for program authority
    #[account(seeds = [b"authority"], bump)]
    pub program_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MintFractions<'info> {
    #[account(mut, has_one = fraction_mint)]
    pub asset: Account<'info, Asset>,
    #[account(mut)]
    pub fraction_mint: Account<'info, Mint>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,
    /// CHECK:
    #[account(seeds = [b"authority"], bump = asset.bump)]
    pub program_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct BurnFractions<'info> {
    #[account(mut, has_one = fraction_mint)]
    pub asset: Account<'info, Asset>,
    #[account(mut)]
    pub fraction_mint: Account<'info, Mint>,
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    /// CHECK:
    #[account(seeds = [b"authority"], bump = asset.bump)]
    pub program_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct TransferWithCompliance<'info> {
    #[account(mut)]
    pub from: Account<'info, TokenAccount>,
    #[account(mut)]
    pub to: Account<'info, TokenAccount>,
    pub from_authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
}

#[error_code]
pub enum RwaError {
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Compliance check failed")]
    ComplianceFailure,
}
