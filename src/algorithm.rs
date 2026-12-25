//! OpenCV AverageHash compares the 8×8 grayscale pixels with the mean
//! rounded to the nearest integer, breaking ties toward even.

use perceptual_core::pixels::{cv_gray, pack_le};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = cv_gray(image, 8, 8);
    let sum: u32 = gray.iter().copied().map(u32::from).sum();
    let mean = (f64::from(sum) / 64.0).round_ties_even() as u8;
    vec![pack_le(gray.into_iter().map(|pixel| pixel > mean))]
}

#[test]
fn rounds_half_to_even_and_packs_rows_lsb_first() {
    for (base, expected) in [(128, "0004000000000000"), (129, "feffffffffffffff")] {
        // Means of 127.5 and 128.5 both round to 128.
        let mut pixels = [base; 8 * 8 * 3];
        pixels[..3].fill(base - 33);
        pixels[30..33].fill(base + 1);
        let image = crate::Rgb {
            width: 8,
            height: 8,
            pixels: &pixels,
        };
        assert_eq!(hash(&image), [expected]);
    }
}
