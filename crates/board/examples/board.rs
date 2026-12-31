//! Draws a board from its lines: board lines.txt out.png [dark] [pdf]
use starfall_board::{ink::*, player::Player, Sheet, WIDE};

fn main() {
    let told: Vec<String> = std::env::args().skip(1).collect();
    let mut sheet = Sheet::new();
    for l in std::fs::read_to_string(&told[0]).unwrap().lines() {
        if let Err(e) = sheet.add(l) {
            println!("{l}\n   {e}")
        }
    }
    println!("{:.0} high, {:.0} s", sheet.high(), Player::default().left(&sheet) / 1000.0);
    let colours = Colours { dark: told.iter().any(|t| t == "dark") };
    let scale = 1.5;
    let mut tile = Tile::new((WIDE * scale) as usize, ((sheet.high() + 40.0) * scale) as usize, (0, 0));
    tile.fill(&sheet, (sheet.items.len(), 0), scale, colours);
    let back = if colours.dark { 0x21 } else { 0xff } as f32;
    let over = |p: &[u8]| [0, 1, 2].map(|i| (p[i] as f32 + back * (1.0 - p[3] as f32 / 255.0)).min(255.0) as u8);
    let flat: Vec<u8> = tile.pixels.chunks(4).flat_map(over).collect();
    let mut e = png::Encoder::new(std::fs::File::create(&told[1]).unwrap(), tile.wide as u32, tile.high as u32);
    e.set_color(png::ColorType::Rgb);
    e.write_header().unwrap().write_image_data(&flat).unwrap();
    if told.iter().any(|t| t == "pdf") {
        std::fs::write(format!("{}.pdf", told[1]), starfall_board::pdf::pdf(&sheet)).unwrap()
    }
}
