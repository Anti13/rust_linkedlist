
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use linkedlist::LinkedList;
// Import your LinkedList here. 
// Note: You may need to make your Node and LinkedList public.

fn bench_linked_list(c: &mut Criterion) {
    let mut group = c.benchmark_group("LinkedList Operations");

group.bench_function("prepend_single", |b| {
    b.iter(|| {
        let mut list = LinkedList::<i32>::new();
        list.prepend(black_box(42));
        // list is dropped here, but it's small, so no crash!
    })
});

    // Benchmark From_Vec (1000 elements)
    group.bench_function("from_vec_1000", |b| {
        b.iter(|| {
            let mut list = LinkedList::<i32>::new();
            let vector: Vec<i32> = (0..1000).collect();
            list.from_vec(black_box(vector))
        })
    });

    // Benchmark Pop
    let mut list = LinkedList::<i32>::new();
    list.prepend(10);
    group.bench_function("pop", |b| {
        b.iter(|| {
            // We prepending inside to ensure there is always something to pop
            list.prepend(10); 
            black_box(list.pop())
        })
    });

    group.finish();
}

criterion_group!(benches, bench_linked_list);
criterion_main!(benches);