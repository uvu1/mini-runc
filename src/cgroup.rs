use nix::unistd::Pid;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

pub fn setup(child: Pid) -> io::Result<PathBuf> {
    let root = env::var_os("MINI_RUNC_CGROUP_ROOT")
        .ok_or_else(|| io::Error::other("MINI_RUNC_CGROUP_ROOT is not set"))?;

    let path = PathBuf::from(root).join(format!("container-{}", child.as_raw()));

    fs::create_dir(&path)?;

    let result = (|| -> io::Result<()> {
        fs::write(path.join("pids.max"), "8")?;

        fs::write(path.join("cpu.max"), "50000 1000000")?;

        fs::write(path.join("memory.max"), (128u64 * 1024 * 1024).to_string())?;

        fs::write(path.join("memory.swap.max"), "0")?;
        fs::write(path.join("cgroup.procs"), child.as_raw().to_string())?;

        Ok(())
    })();

    if let Err(err) = result {
        let _ = fs::remove_dir(&path);
        return Err(err);
    }

    Ok(path)
}

pub fn cleanup(path: &Path) -> io::Result<()> {
    fs::remove_dir(path)
}
