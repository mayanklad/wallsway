use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Fingerprint { hash: u64, rgb: [u8; 3] }

pub fn fingerprint(bytes: &[u8]) -> Result<Fingerprint> {
    let image = image::load_from_memory(bytes)?;
    let gray = image.resize_exact(9, 8, image::imageops::FilterType::Triangle).to_luma8();
    let mut hash = 0u64;
    for y in 0..8 { for x in 0..8 {
        hash = (hash << 1) | u64::from(gray.get_pixel(x,y)[0] > gray.get_pixel(x+1,y)[0]);
    }}
    let small = image.resize_exact(16,16,image::imageops::FilterType::Triangle).to_rgb8();
    let mut sums = [0u32;3];
    for pixel in small.pixels() { for c in 0..3 { sums[c] += u32::from(pixel[c]); }}
    Ok(Fingerprint { hash, rgb: sums.map(|v| (v/256) as u8) })
}
fn color_distance(a: Fingerprint,b: Fingerprint)->f64 {
    a.rgb.iter().zip(b.rgb).map(|(&x,y)| f64::from(x.abs_diff(y))).sum::<f64>() / 765.0
}
pub fn near_duplicate(a: Fingerprint,b: Fingerprint)->bool {
    (a.hash ^ b.hash).count_ones() <= 5 && color_distance(a,b) < 0.08
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn identical_is_duplicate(){let a=Fingerprint{hash:42,rgb:[20,30,40]};assert!(near_duplicate(a,a));}
    #[test] fn different_color_is_not_duplicate(){let a=Fingerprint{hash:0,rgb:[0,0,0]};let b=Fingerprint{hash:0,rgb:[255,255,255]};assert!(!near_duplicate(a,b));}
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn hash_distance_boundary() {
        let a = Fingerprint { hash: 0, rgb: [100; 3] };
        assert!(near_duplicate(a, Fingerprint { hash: 31, rgb: [100; 3] }));
        assert!(!near_duplicate(a, Fingerprint { hash: 63, rgb: [100; 3] }));
    }
}
