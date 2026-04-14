use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_noop(c: &mut Criterion) {
    c.bench_function("smoke_noop", |b| b.iter(|| black_box(1u64)));
}

criterion_group!(benches, bench_noop);
criterion_main!(benches);
