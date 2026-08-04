use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use sort_test::{bubble, merge};

fn get_random_vec(n: usize) -> Vec<usize> {
    let mut rng: StdRng = StdRng::seed_from_u64(42);
    let mut vec: Vec<usize> = (0..n).collect();
    vec.shuffle(&mut rng);
    vec
}

fn bench(c: &mut Criterion) {
    let mut sort = c.benchmark_group("sort");
    for arr_size in [
        2, 5, 8, 10, 16, 100, 128, 500, 512, 1000, 1024, 2000, 2048, 8000, 8192, 10_000, 16_000,
        16_384, 32_000, 32_768, 50_000, 100_000, 250_000, 500_000, 750_000, 1_000_000,
    ] {
        sort.bench_with_input(BenchmarkId::new("bubble", arr_size), &arr_size, |c, i| {
            let arr = get_random_vec(*i);
            c.iter(|| bubble::bubble_sort(&mut arr.clone()))
        });
        sort.bench_with_input(BenchmarkId::new("merge", arr_size), &arr_size, |c, i| {
            let arr = get_random_vec(*i);
            c.iter(|| merge::merge_sort(&mut arr.clone()))
        });
        // sort.bench_with_input(BenchmarkId::new("merge_bottom_up", arr_size), &arr_size, |c, i| {
        //     let arr = get_random_vec(*i);
        //     c.iter(|| merge::merge_bottom_up_sort(&mut arr.clone()))
        // });
    }
    sort.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
