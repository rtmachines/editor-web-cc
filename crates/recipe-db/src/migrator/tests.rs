use std::fs;
use std::path::Path;

use super::CONCURRENT_INDEXES;

const NO_TRANSACTION: &str = "-- no-transaction";

/// The pair of version and index name of each `-- no-transaction` file of `migrations/`.
fn indexes_of_files() -> Vec<(i64, String)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    let mut pairs = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        if text.lines().next() != Some(NO_TRANSACTION) {
            continue;
        }
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let version: i64 = file.split('_').next().unwrap().parse().unwrap();
        assert!(
            text.contains("INDEX CONCURRENTLY"),
            "{file} builds no concurrent index"
        );
        let name = text
            .split_whitespace()
            .skip_while(|word| *word != "CONCURRENTLY")
            .nth(1)
            .expect("an index name after CONCURRENTLY");
        pairs.push((version, name.to_owned()));
    }
    pairs.sort();
    pairs
}

#[test]
fn concurrent_indexes_equal_the_no_transaction_files_of_migrations() {
    let listed: Vec<(i64, String)> = CONCURRENT_INDEXES
        .iter()
        .map(|&(version, name)| (version, name.to_owned()))
        .collect();

    assert_eq!(listed, indexes_of_files());
}
