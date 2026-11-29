//! Tone-based appearance analysis, independent of novelty and history.
use anyhow::Result;
use crate::Mode;

pub fn scores(bytes: &[u8]) -> Result<(f64,f64)> {
    let img = image::load_from_memory(bytes)?.resize(128,128,image::imageops::FilterType::Triangle).to_rgb8();
    let mut tones = Vec::new();
    for p in img.pixels() {
        let linear = |v:u8| { let x=f64::from(v)/255.; if x<=0.04045 {x/12.92} else {((x+0.055)/1.055).powf(2.4)} };
        let y=0.2126*linear(p[0])+0.7152*linear(p[1])+0.0722*linear(p[2]);
        let l=if y<=0.008856 {903.3*y} else {116.*y.cbrt()-16.};
        tones.push(l/100.);
    }
    tones.sort_by(f64::total_cmp);
    let n=tones.len();
    let median=tones[n/2];
    let dark=tones.iter().filter(|&&v|v<0.30).count() as f64/n as f64;
    let bright=tones.iter().filter(|&&v|v>0.75).count() as f64/n as f64;
    // Median establishes dominant tone; area fractions prevent tiny highlights
    // or shadows from determining the category.
    Ok(((0.65*median+0.35*(1.-dark)).clamp(0.,1.),(0.65*(1.-median)+0.35*(1.-bright)).clamp(0.,1.)))
}
pub fn eligible(mode:Mode, (light,dark):(f64,f64))->bool {
    match mode {Mode::Normal|Mode::System=>true, Mode::Light=>light>=0.60, Mode::Dark=>dark>=0.60, Mode::Balanced=>light>=0.60&&dark>=0.60}
}
#[cfg(test)] mod tests {
 use super::*;
 fn gray(v:u8)->(f64,f64){let img=image::RgbImage::from_pixel(32,32,image::Rgb([v,v,v]));let mut b=std::io::Cursor::new(Vec::new());img.write_to(&mut b,image::ImageFormat::Png).unwrap();scores(b.get_ref()).unwrap()}
 #[test] fn tonal_examples(){assert!(eligible(Mode::Dark,gray(20)));assert!(!eligible(Mode::Light,gray(20)));assert!(eligible(Mode::Light,gray(235)));assert!(!eligible(Mode::Dark,gray(235)));assert!(eligible(Mode::Balanced,gray(119)));}
 #[test] fn overlap(){for l in 0..=100 {for d in 0..=100 {let p=(l as f64/100.,d as f64/100.);assert_eq!(eligible(Mode::Balanced,p),eligible(Mode::Light,p)&&eligible(Mode::Dark,p));assert!(eligible(Mode::Normal,p));}}}
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn thresholds_are_inclusive() {
        assert!(eligible(Mode::Light, (0.60, 0.0)));
        assert!(eligible(Mode::Dark, (0.0, 0.60)));
        assert!(eligible(Mode::Balanced, (0.60, 0.60)));
        assert!(!eligible(Mode::Balanced, (0.59, 0.60)));
        assert!(!eligible(Mode::Balanced, (0.60, 0.59)));
    }
}
