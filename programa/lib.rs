use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

// Solana Playground reemplaza este ID al compilar (Build)
declare_id!("11111111111111111111111111111111");

#[program]
pub mod punto_de_venta {
    use super::*;

    /// Cobra una venta: transfiere SOL del cliente al comercio
    /// y registra el importe en pesos (en centavos).
    pub fn pagar(ctx: Context<Pagar>, lamports: u64, centavos_mxn: u64) -> Result<()> {
        require!(lamports > 0 && centavos_mxn > 0, ErrorVenta::MontoInvalido);

        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.cliente.to_account_info(),
                    to: ctx.accounts.comercio.to_account_info(),
                },
            ),
            lamports,
        )?;

        emit!(VentaPagada {
            cliente: ctx.accounts.cliente.key(),
            comercio: ctx.accounts.comercio.key(),
            lamports,
            centavos_mxn,
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Pagar<'info> {
    #[account(mut)]
    pub cliente: Signer<'info>,
    #[account(mut)]
    pub comercio: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct VentaPagada {
    pub cliente: Pubkey,
    pub comercio: Pubkey,
    pub lamports: u64,
    pub centavos_mxn: u64,
}

#[error_code]
pub enum ErrorVenta {
    #[msg("El monto debe ser mayor a cero")]
    MontoInvalido,
}
