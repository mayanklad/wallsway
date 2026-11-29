use anyhow::Result;
use std::{fs, path::Path, time::{Duration, Instant}};

pub fn revision(root: &Path) -> Result<u64> {
    match fs::read_to_string(root.join("schedule.revision")) {
        Ok(value) => Ok(value.trim().parse()?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e.into()),
    }
}

// Callers hold the existing operation lock.
pub fn bump(root: &Path) -> Result<()> {
    super::atomic(&root.join("schedule.revision"), revision(root)?.wrapping_add(1).to_string().as_bytes())
}

pub struct Timer { deadline: Option<Instant> }
impl Timer {
    pub fn new(paused: bool, interval: Duration, now: Instant, startup: bool) -> Self {
        Self { deadline: if paused { None } else { Some(if startup { now } else { now + interval }) } }
    }
    pub fn due(&self, now: Instant) -> bool { self.deadline.is_some_and(|deadline| now >= deadline) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_discards_old_deadline() {
        let now=Instant::now(); let old=Timer::new(false,Duration::from_secs(60),now,false);
        let reset=Timer::new(false,Duration::from_secs(600),now+Duration::from_secs(15),false);
        assert!(old.due(now+Duration::from_secs(60)));
        assert!(!reset.due(now+Duration::from_secs(60)));
        assert!(reset.due(now+Duration::from_secs(615)));
    }
    #[test]
    fn pause_and_resume() {
        let now=Instant::now(); let paused=Timer::new(true,Duration::from_secs(60),now,true);
        assert!(!paused.due(now+Duration::from_secs(3600)));
        let resumed=Timer::new(false,Duration::from_secs(60),now,false);
        assert!(!resumed.due(now)); assert!(resumed.due(now+Duration::from_secs(60)));
    }
    #[test]
    fn startup_is_immediate_only_when_active() {
        let now=Instant::now(); assert!(Timer::new(false,Duration::from_secs(60),now,true).due(now));
        assert!(!Timer::new(true,Duration::from_secs(60),now,true).due(now));
    }
    #[test]
    fn revision_changes() {
        let dir=tempfile::tempdir().unwrap(); assert_eq!(revision(dir.path()).unwrap(),0);
        bump(dir.path()).unwrap(); assert_eq!(revision(dir.path()).unwrap(),1);
        bump(dir.path()).unwrap(); assert_eq!(revision(dir.path()).unwrap(),2);
    }
}
