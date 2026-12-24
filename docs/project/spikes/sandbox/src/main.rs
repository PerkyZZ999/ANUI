//! DISPOSABLE spike: QuickJS limits + no ambient globals; SQLite FTS5 availability.
use rquickjs::{Context, Function, Runtime};
use std::time::{Duration, Instant};
fn run(src: &str) -> String {
    let rt = Runtime::new().unwrap();
    rt.set_memory_limit(16 << 20); rt.set_max_stack_size(256 << 10);
    let t = Instant::now();
    rt.set_interrupt_handler(Some(Box::new(move || t.elapsed() > Duration::from_millis(200))));
    let cx = Context::full(&rt).unwrap();
    let r = cx.with(|c| {
        c.globals().set("search", Function::new(c.clone(), |q: String| format!("hit:{q}")).unwrap()).unwrap();
        match c.eval::<rquickjs::Coerced<String>, _>(src) { Ok(v) => format!("ok {}", v.0), Err(e) => format!("err {e} {:?}", c.catch().as_exception().and_then(|x| x.message())) }
    });
    format!("{r} [{} ms]", t.elapsed().as_millis())
}
fn main() {
    for (n, s) in [("call", "search('button')"), ("globals", "[typeof require, typeof process, typeof fetch, typeof std, typeof os, typeof Deno].join()"),
        ("loop", "for(;;){}"), ("memory", "let a=[];for(;;)a.push(new Array(1e5).fill(1))"), ("stack", "(function f(){f()})()"), ("regex", "/(a+)+$/.test('a'.repeat(40)+'b')"), ("import", "import('fs');'requested'")] { println!("{n}: {}", run(s)); }
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch("create virtual table c using fts5(id, intent); insert into c values('button','trigger an action'),('switch','toggle a setting on or off');").unwrap();
    let id: String = db.query_row("select id from c where c match ?1 order by bm25(c) limit 1", ["toggle"], |r| r.get(0)).unwrap();
    println!("fts5: {id} sqlite {}", rusqlite::version());
}
