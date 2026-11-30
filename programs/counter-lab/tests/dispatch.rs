use anchor_lang::prelude::*;
use anchor_lang::InstructionData;
use counter_lab::{entry, instruction, Counter, ID};

// Start with an initialized account and pass the instruction through Anchor's
// native entrypoint. The System Program CPI used by initialize is outside this test.
#[test]
fn increment_dispatch_writes_the_owners_counter() {
    let owner = Pubkey::new_unique();
    let (counter, _) = Pubkey::find_program_address(&[b"counter", owner.as_ref()], &ID);
    let system_program = Pubkey::default();
    let mut data = Vec::new();
    Counter { value: 41 }.try_serialize(&mut data).unwrap();
    println!("account_before={data:02x?}");
    let mut owner_lamports = 1;
    let mut counter_lamports = 1;
    let instruction_data = instruction::Increment {}.data();

    println!("increment_instruction={instruction_data:02x?}");

    {
        let owner_info = AccountInfo::new(
            &owner,
            true,
            false,
            &mut owner_lamports,
            &mut [],
            &system_program,
            false,
        );
        let counter_info = AccountInfo::new(
            &counter,
            false,
            true,
            &mut counter_lamports,
            &mut data,
            &ID,
            false,
        );
        entry(&ID, &[owner_info, counter_info], &instruction_data).unwrap();
    }

    let saved = Counter::try_deserialize(&mut data.as_slice()).unwrap();
    assert_eq!(saved.value, 42);
    println!("account_after={data:02x?}");
}
