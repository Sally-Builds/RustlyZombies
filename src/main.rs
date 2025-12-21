use sha3::{Digest, Keccak256};

const  DNA_DIGITS: u32 = 16;
const DNA_MODULUS: u128 = 10u128.pow(DNA_DIGITS); 

#[derive(Debug)]
pub struct Zombie {
    pub name: String,
    pub dna: u128,
}
fn main() {
    
}

pub fn create_random_zombie(name: &str) -> Zombie {
    let rand_dna = generate_random_dna(&name);
     create_zombie(&name, rand_dna)
}


fn create_zombie(name: &str, dna: u128) -> Zombie{
    let zombie = Zombie {
        name: name.to_owned(),
        dna,
    };

    zombie
}

fn generate_random_dna(str: &str) -> u128{
    let mut hasher = Keccak256::new();
    hasher.update(str.as_bytes());
    let hash_result = hasher.finalize();
    
    let rand = u128::from_be_bytes(hash_result[..16].try_into().unwrap());
    rand % DNA_MODULUS
}

#[cfg(test)]
mod test {
    #[test]
    fn test_create_random_zombie() {
        use crate::create_random_zombie;
        let zombie = create_random_zombie("Joshua");

        assert_eq!(zombie.name, "Joshua")
    }
}