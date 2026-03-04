use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use nodus_engine::stages::chunker::chunk_file;
use nodus_protocols::local::Local as LocalProto;
use nodus_protocols::Protocol;
use tokio::runtime::Runtime;
use std::fs;
use std::path::PathBuf;

fn bench_chunker(c: &mut Criterion) {
    let td = tempfile::tempdir().unwrap();
    let f = td.path().join("file.bin");
    let data = vec![7u8; 64 * 1024 * 1024];
    fs::write(&f, &data).unwrap();

    c.bench_function("chunk_file_8MB", |b| {
        b.iter(|| {
            let _ = chunk_file(black_box(&f), 8 * 1024 * 1024).unwrap();
        })
    });
}

fn bench_local_put(c: &mut Criterion) {
    let td = tempfile::tempdir().unwrap();
    let src_path: PathBuf = td.path().join("src.bin");
    fs::write(&src_path, vec![9u8; 32 * 1024 * 1024]).unwrap();

    let dest = tempfile::tempdir().unwrap();
    let dest_root: PathBuf = dest.path().to_path_buf();

    let rt = Runtime::new().unwrap();

    c.bench_function("local_put_32MB", |b| {b.to_async(&rt).iter_batched(
            || {
                let p = LocalProto::new(&dest_root);
                let dst = format!("dst-{}.bin", uuid::Uuid::new_v4());
                let src = src_path.clone();
                (p, src, dst)
            },
            |(mut p, src, dst)| async move {
                p.put(&src, &dst).await.unwrap();
            },
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(benches, bench_chunker, bench_local_put);
criterion_main!(benches);

