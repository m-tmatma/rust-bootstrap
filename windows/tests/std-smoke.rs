use std::collections::HashMap;
use std::io::{Read, Write};
use std::cell::Cell;
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
thread_local!(static T: Cell<u32> = Cell::new(1));
fn main() {
    println!("hello {} {}", std::env::consts::OS, std::env::consts::ARCH);
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 { println!("child got {:?}", &args[1..]); std::process::exit(7); }
    let mut m = HashMap::new();
    for i in 0..1000u32 { m.insert(i, i as u128 * 3); }
    println!("sum {}", m.values().sum::<u128>());
    let h: Vec<_> = (0..4u64).map(|i| std::thread::spawn(move || { T.with(|t| t.set(5)); i * i })).collect();
    println!("threads {:?} tls {}", h.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>(), T.with(|t| t.get()));
    let (tx, rx) = std::sync::mpsc::channel();
    let t = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(50)); tx.send(42).unwrap(); });
    println!("recv {}", rx.recv().unwrap()); t.join().unwrap();
    let p = std::env::temp_dir().join("mrustc_t1.txt");
    std::fs::File::create(&p).unwrap().write_all("日本語\n".as_bytes()).unwrap();
    let mut s = String::new();
    std::fs::File::open(&p).unwrap().read_to_string(&mut s).unwrap();
    println!("file {:?} {}", s, std::fs::metadata(&p).unwrap().len());
    std::fs::remove_file(&p).unwrap();
    println!("missing {:?}", std::fs::File::open("nope").unwrap_err().kind());
    println!("float {} {:e}", 1.5f64.powi(3), 1234.5f32);
    let r = std::panic::catch_unwind(|| { let _d = D("in unwind"); if std::hint::black_box(true) { panic!("boom {}", 1); } 3u8 });
    if let Err(e) = &r { println!("payload {:?} {}", e.downcast_ref::<String>(), e.is::<&'static str>()); }
    { use std::any::{Any, TypeId}; struct A; struct B;
      let v: Vec<Box<dyn Any>> = vec![Box::new(A), Box::new(B), Box::new(1u8), Box::new(())];
      println!("any {:?}", v.iter().map(|x| (x.is::<A>(), x.is::<B>(), x.is::<u8>(), x.is::<()>())).collect::<Vec<_>>());
      println!("tid {} {}", TypeId::of::<A>() == TypeId::of::<B>(), TypeId::of::<u8>() == TypeId::of::<u8>()); }
    println!("caught {}", r.is_err());
    let o = std::process::Command::new(std::env::current_exe().unwrap()).args(["a b", "\"q\""]).output().unwrap();
    println!("child {:?} {:?}", o.status.code(), String::from_utf8_lossy(&o.stdout));
}
