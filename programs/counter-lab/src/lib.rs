use anchor_lang::prelude::*;

declare_id!("7r3iSTH51fP3JEyyWGhtvMyqif5r4jjTXufKD9az5ULU");

const COUNTER_SEED: &[u8] = b"counter";

#[program]
pub mod counter_lab {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.value = 0;
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        ctx.accounts.counter.increment()
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = Counter::DISCRIMINATOR.len() + Counter::INIT_SPACE,
        seeds = [COUNTER_SEED, owner.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, Counter>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    pub owner: Signer<'info>,
    #[account(mut, seeds = [COUNTER_SEED, owner.key().as_ref()], bump)]
    pub counter: Account<'info, Counter>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub value: u64,
}

impl Counter {
    fn increment(&mut self) -> Result<()> {
        self.value = self.value.checked_add(1).ok_or(CounterError::Overflow)?;
        Ok(())
    }
}

#[error_code]
pub enum CounterError {
    #[msg("The counter has reached its maximum value.")]
    Overflow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successive_increments_accumulate() {
        let mut counter = Counter { value: 0 };
        counter.increment().unwrap();
        assert_eq!(counter.value, 1);
        counter.increment().unwrap();
        assert_eq!(counter.value, 2);
    }

    #[test]
    fn final_increment_succeeds_then_overflow_preserves_value() {
        let mut counter = Counter {
            value: u64::MAX - 1,
        };
        counter.increment().unwrap();
        assert_eq!(counter.value, u64::MAX);
        assert_eq!(
            counter.increment().unwrap_err(),
            CounterError::Overflow.into()
        );
        assert_eq!(counter.value, u64::MAX);
    }

    #[test]
    fn serialized_account_fits_the_allocated_space() {
        let mut bytes = Vec::new();
        Counter { value: 42 }.try_serialize(&mut bytes).unwrap();
        assert_eq!(
            bytes.len(),
            Counter::DISCRIMINATOR.len() + Counter::INIT_SPACE
        );
        assert_eq!(
            Counter::try_deserialize(&mut bytes.as_slice())
                .unwrap()
                .value,
            42
        );
    }
}
