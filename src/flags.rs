//! Small built-in flag icons, independent of emoji-font support.
use crate::i18n::Language;
pub const WIDTH: u32 = 28;
pub const HEIGHT: u32 = 18;
pub fn rgba(language: Language) -> Vec<u8> {
    let mut data = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let rgb = match language {
                Language::English => {
                    if x < 12 && y < 10 {
                        if x % 3 == 1 && y % 3 == 1 { [255,255,255] } else { [40,55,115] }
                    } else if (y * 13 / HEIGHT) % 2 == 0 { [190,25,45] } else { [255,255,255] }
                }
                Language::Portuguese => {
                    let dx=x as i32-14; let dy=y as i32-9;
                    if dx*dx+dy*dy <= 20 {
                        if dy == 0 { [255,255,255] } else { [30,55,145] }
                    } else if dx.abs()*6+dy.abs()*11 <= 66 { [255,220,0] } else { [0,150,70] }
                }
                Language::Spanish => {
                    if y < 4 || y >= 14 { [180,25,35] }
                    else if (6..=8).contains(&x) && (7..=11).contains(&y) { [180,25,35] }
                    else { [255,200,35] }
                }
                Language::Greek => {
                    if x < 10 && y < 10 {
                        if (4..6).contains(&x) || (4..6).contains(&y) { [255,255,255] } else { [15,95,175] }
                    } else if (y / 2) % 2 == 0 { [15,95,175] } else { [255,255,255] }
                }
            };
            data.extend_from_slice(&[rgb[0],rgb[1],rgb[2],255]);
        }
    }
    data
}
