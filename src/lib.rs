use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};

declare_id!("G5y7sfgK1bbR1ZRyNqL3JxNvQnW8HsBhtTGNNBGTTTTR");

#[program]
pub mod nft_metadata_vault {
    use super::*;

    pub fn initialize_nft_vault(
        ctx: Context<InitializeNftVault>,
        metadata_payload: String,
    ) -> Result<()> {
        let vault = &mut ctx.accounts.nft_vault;
        
        // Ensure the signer actually holds the NFT to initialize its vault
        require!(ctx.accounts.user_token_account.amount == 1, VaultError::NotOwner);
        require!(ctx.accounts.nft_mint.supply == 1, VaultError::NotAnNft);

        vault.mint = ctx.accounts.nft_mint.key();
        vault.metadata_payload = metadata_payload;
        vault.bump = ctx.bumps.nft_vault;
        
        Ok(())
    }

    pub fn update_payload(
        ctx: Context<UpdatePayload>,
        new_payload: String,
    ) -> Result<()> {
        // Ensure only the current verified holder of the NFT can mutate its linked PDA
        require!(ctx.accounts.user_token_account.amount == 1, VaultError::NotOwner);

        let vault = &mut ctx.accounts.nft_vault;
        vault.metadata_payload = new_payload;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeNftVault<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        constraint = user_token_account.mint == nft_mint.key(),
        constraint = user_token_account.owner == user.key()
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = user,
        space = 8 + NftVault::INIT_SPACE,
        seeds = [b"nft_vault", nft_mint.key().as_ref()],
        bump
    )]
    pub nft_vault: Account<'info, NftVault>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdatePayload<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        constraint = user_token_account.mint == nft_mint.key(),
        constraint = user_token_account.owner == user.key()
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        seeds = [b"nft_vault", nft_mint.key().as_ref()],
        bump = nft_vault.bump
    )]
    pub nft_vault: Account<'info, NftVault>,
}

#[account]
#[derive(InitSpace)]
pub struct NftVault {
    pub mint: Pubkey,
    #[max_len(200)]
    pub metadata_payload: String,
    pub bump: u8,
}

#[error_code]
pub enum VaultError {
    #[msg("You do not hold this NFT in your wallet.")]
    NotOwner,
    #[msg("This mint is not a valid 1-of-1 NFT.")]
    NotAnNft,
}
