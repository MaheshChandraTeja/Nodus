use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleReceipt {
    pub algorithm: &'static str,     
    pub chunks: usize,
    pub root: String,                
}

pub fn merkle_root_hex(mut leaves_hex: Vec<String>) -> String {
    if leaves_hex.is_empty() {
        return blake3::hash(&[]).to_hex().to_string();
    }
    while leaves_hex.len() > 1 {
        let mut next = Vec::with_capacity((leaves_hex.len() + 1)/2);
        for pair in leaves_hex.chunks(2) {
            let left = &pair[0];
            let right = if pair.len() == 2 { &pair[1] } else { &pair[0] }; 
            let mut buf = Vec::with_capacity(left.len()/2 + right.len()/2);
            buf.extend_from_slice(&hex::decode(left).unwrap());
            buf.extend_from_slice(&hex::decode(right).unwrap());
            next.push(blake3::hash(&buf).to_hex().to_string());
        }
        leaves_hex = next;
    }
    leaves_hex.remove(0)
}

pub fn build_receipt(chunks_hex: Vec<String>) -> MerkleReceipt {
    MerkleReceipt {
        algorithm: "blake3",
        chunks: chunks_hex.len(),
        root: merkle_root_hex(chunks_hex),
    }
}

