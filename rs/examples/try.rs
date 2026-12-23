fn main() {
    let d = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/words.bin")).unwrap();
    let db = combine::db::Db::open(&d).unwrap();
    let own = combine::mine::read(&db, &std::env::var("MINE").unwrap_or_default());
    let db = db.with(&own);
    let a: Vec<String> = std::env::args().skip(1).collect();
    for p in a.chunks(2) {
        let t = std::time::Instant::now();
        println!("{}\n#{:?}", combine::pair::json(&combine::pair::pair(&db, &p[0], &p[1], std::env::var("SEED").map_or(0, |s| s.parse().unwrap()))), t.elapsed());
    }
}
