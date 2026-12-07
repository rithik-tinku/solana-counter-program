use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
};

pub mod instructions;
use instructions::CounterInstructions;

#[derive(BorshSerialize, BorshDeserialize, Debug, PartialEq, Eq)]
pub struct CounterAccount {
    pub counter: u32,
}

entrypoint!(process_instruction);

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("Counter program entry point");

    let instruction = CounterInstructions::unpack(instruction_data)?;

    let accounts_iter = &mut accounts.iter();
    let account = next_account_info(accounts_iter)?;

    if !account.is_writable {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut counter_account = CounterAccount::try_from_slice(&account.data.borrow())?;

    match instruction {
        CounterInstructions::Increment(value) => {
            counter_account.counter = counter_account.counter.saturating_add(value);
        }
        CounterInstructions::Decrement(value) => {
            counter_account.counter = counter_account.counter.saturating_sub(value);
        }
        CounterInstructions::Update(args) => {
            counter_account.counter = args.value;
        }
        CounterInstructions::Reset => {
            counter_account.counter = 0;
        }
    }

    counter_account.serialize(&mut &mut account.data.borrow_mut()[..])?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use instructions::UpdateArgs;
    use solana_program_test::*;
    use solana_sdk::{
        account::Account,
        instruction::{AccountMeta, Instruction},
        pubkey::Pubkey,
        signature::Signer,
        transaction::Transaction,
    };

    fn create_instruction(
        program_id: Pubkey,
        counter_pubkey: Pubkey,
        variant: u8,
        payload: Option<u32>,
    ) -> Instruction {
        let mut data = vec![variant];
        if let Some(val) = payload {
            data.extend_from_slice(&val.to_le_bytes());
        }
        Instruction::new_with_bytes(
            program_id,
            &data,
            vec![AccountMeta::new(counter_pubkey, false)],
        )
    }

    #[tokio::test]
    async fn test_counter_operations() {
        let program_id = Pubkey::new_unique();
        let counter_pubkey = Pubkey::new_unique();

        let mut program_test = ProgramTest::new(
            "counter",
            program_id,
            processor!(process_instruction),
        );

        let initial_state = CounterAccount { counter: 0 };
        let mut initial_data = vec![0u8; 4];
        initial_state
            .serialize(&mut &mut initial_data[..])
            .expect("Failed to serialize initial state");

        program_test.add_account(
            counter_pubkey,
            Account {
                lamports: 1_000_000,
                data: initial_data,
                owner: program_id,
                ..Account::default()
            },
        );

        let (mut banks_client, payer, recent_blockhash) = program_test.start().await;

        // 1. Increment(5) -> 5
        let tx = Transaction::new_signed_with_payer(
            &[create_instruction(program_id, counter_pubkey, 0, Some(5))],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        banks_client.process_transaction(tx).await.unwrap();

        let account = banks_client
            .get_account(counter_pubkey)
            .await
            .unwrap()
            .unwrap();
        let state = CounterAccount::try_from_slice(&account.data).unwrap();
        assert_eq!(state.counter, 5);

        // 2. Decrement(2) -> 3
        let recent_blockhash = banks_client.get_latest_blockhash().await.unwrap();
        let tx = Transaction::new_signed_with_payer(
            &[create_instruction(program_id, counter_pubkey, 1, Some(2))],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        banks_client.process_transaction(tx).await.unwrap();

        let account = banks_client
            .get_account(counter_pubkey)
            .await
            .unwrap()
            .unwrap();
        let state = CounterAccount::try_from_slice(&account.data).unwrap();
        assert_eq!(state.counter, 3);

        // 3. Decrement(100) -> 0 (floors cleanly at 0)
        let recent_blockhash = banks_client.get_latest_blockhash().await.unwrap();
        let tx = Transaction::new_signed_with_payer(
            &[create_instruction(program_id, counter_pubkey, 1, Some(100))],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        banks_client.process_transaction(tx).await.unwrap();

        let account = banks_client
            .get_account(counter_pubkey)
            .await
            .unwrap()
            .unwrap();
        let state = CounterAccount::try_from_slice(&account.data).unwrap();
        assert_eq!(state.counter, 0);

        // 4. Update(42) -> 42
        let recent_blockhash = banks_client.get_latest_blockhash().await.unwrap();
        let tx = Transaction::new_signed_with_payer(
            &[create_instruction(program_id, counter_pubkey, 2, Some(42))],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        banks_client.process_transaction(tx).await.unwrap();

        let account = banks_client
            .get_account(counter_pubkey)
            .await
            .unwrap()
            .unwrap();
        let state = CounterAccount::try_from_slice(&account.data).unwrap();
        assert_eq!(state.counter, 42);

        // 5. Reset -> 0
        let recent_blockhash = banks_client.get_latest_blockhash().await.unwrap();
        let tx = Transaction::new_signed_with_payer(
            &[create_instruction(program_id, counter_pubkey, 3, None)],
            Some(&payer.pubkey()),
            &[&payer],
            recent_blockhash,
        );
        banks_client.process_transaction(tx).await.unwrap();

        let account = banks_client
            .get_account(counter_pubkey)
            .await
            .unwrap()
            .unwrap();
        let state = CounterAccount::try_from_slice(&account.data).unwrap();
        assert_eq!(state.counter, 0);
    }

    #[test]
    fn test_unpack_instructions() {
        let inc = CounterInstructions::unpack(&[0, 5, 0, 0, 0]).unwrap();
        assert_eq!(inc, CounterInstructions::Increment(5));

        let dec = CounterInstructions::unpack(&[1, 2, 0, 0, 0]).unwrap();
        assert_eq!(dec, CounterInstructions::Decrement(2));

        let upd = CounterInstructions::unpack(&[2, 42, 0, 0, 0]).unwrap();
        assert_eq!(upd, CounterInstructions::Update(UpdateArgs { value: 42 }));

        let rst = CounterInstructions::unpack(&[3]).unwrap();
        assert_eq!(rst, CounterInstructions::Reset);

        assert!(CounterInstructions::unpack(&[]).is_err());
        assert!(CounterInstructions::unpack(&[4]).is_err());
    }
}

