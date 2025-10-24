use rand::RngCore;
use rand::rngs::OsRng;
use solana_sdk::signature::{Keypair, Signer};
use solana_sdk::signer::SeedDerivable;
use solana_sdk::signer::keypair::keypair_from_seed;

fn create_wallet_with_seed(seed: &[u8; 32]) -> Keypair {
    keypair_from_seed(seed).expect("Failed to create keypair from seed")
}

fn recover_wallet_with_seed(seed: &str) -> Keypair {
    let seed_bytes = hex::decode(seed).expect("Failed to decode hex seed");
    let mut seed_array = [0u8; 32];
    seed_array.copy_from_slice(&seed_bytes);
    Keypair::from_seed(&seed_array).expect("Failed to create keypair from seed")
}

#[cfg(test)]
mod test {
    use super::*;
    use rand::RngCore;
    use solana_sdk::bs58;
    use solana_sdk::signature::Signer;
    #[test]
    fn test_create_wallet_with_seed() {
        let mut rnd = rand::rng();
        let mut seed: [u8; 32] = [0u8; 32];
        rnd.fill_bytes(&mut seed);
        let the_seed = hex::encode(seed);
        let keypair = create_wallet_with_seed(&seed);
        println!("Using seed (hex): {}", the_seed);
        println!("Wallet address: {}", keypair.pubkey());
        let mut full_keypair = [0u8; 64];
        full_keypair[..32].copy_from_slice(keypair.secret_bytes());
        full_keypair[32..].copy_from_slice(&keypair.pubkey().to_bytes());
        println!(
            "Secret key (bytes): {:?}",
            bs58::encode(full_keypair).into_string()
        );
    }
}