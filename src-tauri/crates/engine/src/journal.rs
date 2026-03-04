use std::{fs::{File, OpenOptions}, io::{Write}, path::PathBuf};

pub struct RunJournal {
    file: File,
    path: PathBuf,
}

impl RunJournal {
    pub fn create(tmp_dir: &str, run_id: &str) -> std::io::Result<Self> {
        let mut path = PathBuf::from(tmp_dir);
        std::fs::create_dir_all(&path)?;
        path.push(format!("run-{}.ndj", run_id));
        let file = OpenOptions::new().create(true).write(true).truncate(true).open(&path)?;
        Ok(Self { file, path })
    }
    pub fn append(&mut self, line: &str) -> std::io::Result<()> {
        writeln!(self.file, "{line}")?;
        self.file.flush()
    }
    pub fn path(&self) -> &PathBuf { &self.path }
}
