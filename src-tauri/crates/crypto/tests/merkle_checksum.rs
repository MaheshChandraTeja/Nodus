use nodus_crypto::{checksum, merkle};

#[test]
fn blake3_bytes_and_merkle() {
    let a = b"alpha";
    let b = b"beta";
    let ha = checksum::blake3_bytes_hex(a);
    let hb = checksum::blake3_bytes_hex(b);
    assert_ne!(ha, hb);
    let root1 = merkle::merkle_root_hex(vec![ha.clone(), hb.clone()]);
    let root2 = merkle::merkle_root_hex(vec![hb, ha]); 
    assert_eq!(root1, root2);
}

