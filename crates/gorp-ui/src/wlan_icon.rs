//! One UI 9's status bar network mark, taken from the phone's own pixels:
//! a fan of three bands over a dot, and the two arrows out and in beside
//! it. Each part is drawn on its own, so the bands light as far as the
//! signal reaches and the arrows as data goes each way.

use crate::canvas::Canvas;
use crate::color::Rgba;
use std::sync::OnceLock;

/// A part of the mark: where it stands in the mark's box and what it covers
/// there, the coverage two hex digits a pixel as the capture gave it.
pub struct Part {
    pub x: u8,
    pub y: u8,
    pub w: u8,
    pub h: u8,
    pub cover: &'static str,
}

/// The mark's box, in the capture's pixels, which were three to a dp.
pub const WIDTH: f32 = 47.0;
pub const HEIGHT: f32 = 34.0;

const BAND1_PART: Part = Part { x: 0, y: 0, w: 33, h: 12, cover: "
000000000000000000000000004e6c7d8d96a0a29c968d79583500000000000000000000000000000000295c8da8c5d7e2ecececececececdecbb7a0773f00000000000000000000003381aecfececececececececececececececececdebb9854000000000000000079b2e4ecececececececd5c7c7c9d3deececececececececc989330000000066aae0ecececececd3aa8560453b3b3d454c54719ac3ececececece8b200002f94d5ecececececae75452b00000000000000000000003b5e98d9ecececec0039aeecececececac662d00000000000000000000000000000000004c89d7ecec31b4ececececbd6a2d00000000000000000000000000000000000000000054b0ecaeececececa0390000000000000000000000000000000000000000000000003183eaececec8b00000000000000000000000000000000000000000000000000000000bbece28300000000000000000000000000000000000000000000000000000000003b7960000000000000000000000000000000000000000000000000000000000000
" };

const BAND2_PART: Part = Part { x: 5, y: 7, w: 28, h: 10, cover: "
0000000000000000000000293b5056412f0000000000000000000000000000000000002b527998a8b7c7cbbdac9c835e33000000000000000000000000377daac9e8ececececececececead3b28d4a00000000000000000075b2e6ececececececececececececececeac3853f00000000003da2e4ecececececcfa69a8d8996a2c1eaececececeabb5a00000052b9ecececece4ac794e290000000000416c9ed9ececececcf6f004ac9ececece4a2662f00000000000000000000005a96d9ecececde77b4ecececdc75000000000000000000000000000000005ec7ecececdea8ececcd640000000000000000000000000000000000004cb2ececd135929c500000000000000000000000000000000000000000358d9e58
" };

const BAND3_PART: Part = Part { x: 10, y: 15, w: 18, h: 8, cover: "
0000000000335e77878b7b683f00000000000000003f7fb0d9ecececece4bb8b50000000000071bdeaecececececececececcd830000007fe2ecececececdcd3eaececececea9c0045e8ecececcf9479625a758bc1ecececec836aecececbd5800000000000045a0ecececa82dbdcfb4430000000000000000009ecfc956004158390000000000000000000000585000
" };

const DOT_PART: Part = Part { x: 16, y: 23, w: 6, h: 6, cover: "
0060949c71003de2ececea7379ececececb76cececececac2bb9e0e4c756003d757d5200
" };

const DOWN_PART: Part = Part { x: 26, y: 19, w: 11, h: 15, cover: "
0000000000663100000000000000007decaa0000000000000000b0ece20000000000000000b2ece40000000000000000b2ece40000000000000000b2ece40000000000000000b2ece400000000417d5800b0ece200457f589eecd95abbece445c9ecc560dcecd7d3ece8c7ece6810079dcececececece68f00000079dcececece492000000000079dcece492000000000000007bb98b000000000000000000390000000000
" };

const UP_PART: Part = Part { x: 35, y: 16, w: 12, h: 15, cover: "
0000000000373f00000000000000000047b2bd4c000000000000004ac5ececc94e000000000047c7ececececcb4c0000004ac7ececececececc94a0000c9ecdeb4ececb4deecc9002fd3cd7760ecec6477cdd12b005e56004aecec5000565c00000000004cecec5000000000000000004cecec5000000000000000004cecec5000000000000000004cecec50000000000000000045ecec4a000000000000000000bdbb00000000000000000000413f0000000000
" };

const PARTS: [Part; 6] = [BAND1_PART, BAND2_PART, BAND3_PART, DOT_PART, DOWN_PART, UP_PART];

/// The mark's parts, by index: the three bands from the outer in, the dot,
/// and the arrows out and in.
pub const BAND1: usize = 0;
pub const BAND2: usize = 1;
pub const BAND3: usize = 2;
pub const DOT: usize = 3;
pub const DOWN: usize = 4;
pub const UP: usize = 5;

/// The coverage of every part, decoded once.
fn covers() -> &'static Vec<Vec<u8>> {
    static DECODED: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    DECODED.get_or_init(|| {
        PARTS
            .iter()
            .map(|p| {
                let digits: Vec<u8> = p.cover.bytes().filter(u8::is_ascii_hexdigit).collect();
                digits.chunks(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).expect("two digits"), 16).expect("hex digits")).collect()
            })
            .collect()
    })
}

/// Draw the part `part` in `ink` over `c`, the mark's box's top left at
/// (`x`, `y`) and `scale` screen pixels to a pixel of the capture.
pub fn draw(c: &mut Canvas, part: usize, x: f32, y: f32, scale: f32, ink: Rgba) {
    let cover = &covers()[part];
    let part = &PARTS[part];
    let alpha = ink.a as f32 / 255.0;
    for row in 0..part.h as usize {
        for col in 0..part.w as usize {
            let a = cover[row * part.w as usize + col] as f32 / 255.0;
            if a <= 0.0 {
                continue;
            }
            // The pixels whose middles the capture's pixel covers.
            let (sx0, sx1) = (x + (part.x as usize + col) as f32 * scale, x + (part.x as usize + col + 1) as f32 * scale);
            let (sy0, sy1) = (y + (part.y as usize + row) as f32 * scale, y + (part.y as usize + row + 1) as f32 * scale);
            for py in sy0.floor() as i32..sy1.ceil() as i32 {
                let cy = py as f32 + 0.5;
                if cy < sy0 || cy >= sy1 {
                    continue;
                }
                for px in sx0.floor() as i32..sx1.ceil() as i32 {
                    let cx = px as f32 + 0.5;
                    if cx < sx0 || cx >= sx1 {
                        continue;
                    }
                    c.blend(px, py, ink, a * alpha);
                }
            }
        }
    }
}
