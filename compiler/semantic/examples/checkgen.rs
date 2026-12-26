//! Contoh: jalankan resolusi + cek tipe pada file .ul.
use unilang_diagnostics::SourceMap;
use unilang_semantic::{check, resolve};
use unilang_syntax::parse;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(path) = args.get(1) else {
        eprintln!("pemakaian: checkgen <file.ul>");
        std::process::exit(2);
    };
    let Some(src) = std::fs::read_to_string(path).ok() else {
        eprintln!("error[UL9001]: tidak bisa membaca {path}");
        std::process::exit(1);
    };
    let out = parse(path, &src);
    let res = resolve(&out.program, SourceMap::new(path, &src));
    println!("-- resolusi --\n{}", res.diags.render_all());
    let c = check(&out.program, &res, SourceMap::new(path, &src));
    println!("-- typeck --\n{}", c.diags.render_all());
}
