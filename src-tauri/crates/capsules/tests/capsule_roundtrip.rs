use nodus_capsules::{pack::pack_from_manifest, apply::apply_capsule};
use nodus_protocols::local::Local;
use nodus_crypto::checksum::blake3_bytes_hex;
use std::fs;

#[tokio::test]
async fn pack_then_apply_local() {
    
    let src_root = tempfile::tempdir().unwrap();
    let rel = "a/hello.txt";
    let abs = src_root.path().join(rel);
    std::fs::create_dir_all(abs.parent().unwrap()).unwrap();
    let bytes = b"capsule test bytes";
    std::fs::write(&abs, bytes).unwrap();

    
    let chunk_hash = blake3_bytes_hex(bytes);
    let manifest = serde_json::json!({
      "version": 1,
      "job_id": "jobs:test",
      "run_id": "runs:test",
      "src_root": src_root.path().to_string_lossy(),
      "dst_kind": "local",
      "created_at": "2025-08-31T00:00:00Z",
      "chunk_size": 1024,
      "policy": {},
      "files": [{ "rel": rel, "size": bytes.len(), "chunks": [{ "index": 0, "size": bytes.len(), "hash": chunk_hash }] }]
    });
    let td = tempfile::tempdir().unwrap();
    let manifest_path = td.path().join("manifest.json");
    std::fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();

    
    let ndc = td.path().join("out.ndc");
    let _hdr = pack_from_manifest(&manifest_path, &ndc).unwrap();

    
    let dest_root = tempfile::tempdir().unwrap();
    let mut proto = Local::new(dest_root.path());
    apply_capsule(&ndc, &mut proto).await.unwrap();

    assert_eq!(fs::read(dest_root.path().join(rel)).unwrap(), bytes);
}

