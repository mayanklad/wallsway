//! Wallpaper filename compatibility and history identity.
use anyhow::{Context, Result, bail};
use std::path::Path;

pub(crate) fn wallpaper_id(name:&str)->Option<&str> {
 if Path::new(name).file_name()?.to_str()? != name {return None}
 let stem=Path::new(name).file_stem()?.to_str()?;
 let id=stem.strip_prefix("wallhaven-").unwrap_or(stem);
 if id.is_empty() || !id.chars().all(|c|c.is_ascii_alphanumeric()) {return None} Some(id)
}
pub(crate) fn history_ranks(history:&[String])->std::collections::HashMap<String,usize>{
 history.iter().enumerate().filter_map(|(i,name)|wallpaper_id(name).map(|id|(id.to_owned(),i))).collect()
}
pub(crate) fn canonical_name(name:&str)->Result<String> {
 let id=wallpaper_id(name).context("Invalid wallpaper filename")?;
 let ext=Path::new(name).extension().and_then(|x|x.to_str()).context("Missing extension")?;
 if !matches!(ext,"jpg"|"png"|"webp"|"jpeg"){bail!("Invalid extension")}
 Ok(format!("wallhaven-{id}.{ext}"))
}
#[cfg(test)]
mod filename_tests {
 use super::*;
 #[test] fn history_uses_latest_occurrence(){let h=vec!["abc123.jpg".into(),"def456.png".into(),"wallhaven-abc123.jpg".into()];let r=history_ranks(&h);assert_eq!(r["abc123"],2);assert_eq!(r["def456"],1);assert!(history_ranks(&[]).is_empty());}
 #[test] fn legacy_and_original_ids() {assert_eq!(wallpaper_id("abc123.jpg"),Some("abc123"));assert_eq!(wallpaper_id("wallhaven-abc123.png"),Some("abc123"));assert_eq!(canonical_name("abc123.jpg").unwrap(),"wallhaven-abc123.jpg");assert!(canonical_name("../abc123.jpg").is_err());}
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn supported_extensions_preserve_identity() {
        for ext in ["jpg", "jpeg", "png", "webp"] {
            let legacy = format!("abc123.{ext}");
            let canonical = format!("wallhaven-abc123.{ext}");
            assert_eq!(canonical_name(&legacy).unwrap(), canonical);
            assert_eq!(canonical_name(&canonical).unwrap(), canonical);
        }
    }
    #[test]
    fn rejects_invalid_names() {
        for name in ["../abc.jpg", "/abc.jpg", "abc.gif", "abc", "wallhaven-.jpg", "a-b.jpg"] {
            assert!(canonical_name(name).is_err(), "{name}");
        }
    }
}
