use std::{env, fs, path::Path};

fn main() {
    slint_build::compile("ui/app.slint").expect("the interface does not compile");
    println!("cargo:rerun-if-changed=assets/star.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let file = Path::new(&env::var("OUT_DIR").unwrap()).join("starfall.res");
        fs::write(&file, resources(&fs::read("assets/star.ico").unwrap())).unwrap();
        println!("cargo:rustc-link-arg-bins={}", file.display());
    }
}

/// What Windows shows of a program before it runs: its icon, in the format linkers take.
/// Written here so that building needs no resource compiler.
fn resources(ico: &[u8]) -> Vec<u8> {
    const ICON: u16 = 3;
    const ICON_GROUP: u16 = 14;
    let number = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let mut out = Vec::new();
    add(&mut out, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for (i, entry) in ico[6..6 + 16 * ico[4] as usize].chunks(16).enumerate() {
        let (size, start) = (number(6 + 16 * i + 8), number(6 + 16 * i + 12));
        let id = i as u16 + 1;
        add(&mut out, ICON, id, &ico[start..start + size]);
        group.extend(&entry[..12]);
        group.extend(id.to_le_bytes());
    }
    add(&mut out, ICON_GROUP, 1, &group);
    out
}

fn add(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for n in [0xFFFF, kind, 0xFFFF, id, 0, 0, 0, 0, 0, 0, 0, 0] {
        out.extend(u16::to_le_bytes(n));
    }
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
