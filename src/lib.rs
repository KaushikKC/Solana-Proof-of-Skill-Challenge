#[cfg(test)]
mod tests {
    use mollusk_svm::{result::Check, Mollusk};
    use solana_address::Address;
    use solana_instruction::Instruction;

    #[test]
    fn test_hello_world() {
        let program_id_keypair_bytes = std::fs::read("deploy/assembly-memo-challenge-keypair.json").unwrap()
            [..32]
            .try_into()
            .expect("slice with incorrect length");
        let program_id = Address::new_from_array(program_id_keypair_bytes);

        // Challenge 1: Test with "Hello, Solana!"
        let instruction1 = Instruction::new_with_bytes(
            program_id,
            &[],
            b"Hello, Solana!".to_vec()
        );

        let mollusk = Mollusk::new(&program_id, "deploy/assembly-memo-challenge");

        let result1 = mollusk.process_and_validate_instruction(
            &instruction1,
            &[],
            &[Check::success()]
        );
        assert!(!result1.program_result.is_err(), "Challenge 1 should succeed");

        // Challenge 2: Test with "Hello, Solana, but different!"
        let instruction2 = Instruction::new_with_bytes(
            program_id,
            &[],
            b"Hello, Solana, but different!".to_vec()
        );

        let result2 = mollusk.process_and_validate_instruction(
            &instruction2,
            &[],
            &[Check::success()]
        );
        assert!(!result2.program_result.is_err(), "Challenge 2 should succeed");
    }
}