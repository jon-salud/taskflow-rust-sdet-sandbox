use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use taskflow_core::{Priority, Task, build_summary_report, find_by_tag};

fn sample_tasks(count: usize) -> Vec<Task> {
    (0..count)
        .map(|i| {
            let priority = match i % 4 {
                0 => Priority::Low,
                1 => Priority::Medium,
                2 => Priority::High,
                _ => Priority::Critical,
            };
            let tag = if i % 3 == 0 { "ci" } else { "core" };
            Task::new(
                format!("TF-{i:04}"),
                format!("Verify rule {i}"),
                priority,
                vec![tag.to_string()],
                15,
            )
            .expect("valid benchmark task")
        })
        .collect()
}

fn bench_task_views(c: &mut Criterion) {
    let tasks = sample_tasks(250);
    c.bench_function("find_by_tag_250", |b| {
        b.iter(|| find_by_tag(black_box(&tasks), black_box("ci")).len())
    });
    c.bench_function("build_summary_report_250", |b| {
        b.iter(|| build_summary_report(black_box(&tasks)).total)
    });
}

criterion_group!(benches, bench_task_views);
criterion_main!(benches);
