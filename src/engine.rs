use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Hap {
    pub sample: String,
    pub time_offset: Duration,
    pub duration: Duration,
}

pub trait StrudelEngine: Send {
    fn compile(&mut self, code: &str) -> Result<(), String>;
    fn query_haps(&mut self, window: Duration) -> Result<Vec<Hap>, String>;
}

#[derive(Debug, Default)]
pub struct BoaEngine {
    code: String,
}

impl BoaEngine {
    pub fn new() -> Self {
        Self::default()
    }
}

impl StrudelEngine for BoaEngine {
    fn compile(&mut self, code: &str) -> Result<(), String> {
        self.code = code.to_string();
        Ok(())
    }

    fn query_haps(&mut self, window: Duration) -> Result<Vec<Hap>, String> {
        if self.code.trim().is_empty() {
            return Ok(Vec::new());
        }

        Ok(vec![Hap {
            sample: "bd".to_string(),
            time_offset: Duration::ZERO,
            duration: window.min(Duration::from_millis(100)),
        }])
    }
}
