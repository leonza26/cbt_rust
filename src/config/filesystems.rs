use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk("media", LocalDisk::new("storage/app/media").mount("/media").public());
    filesystems.add_disk("backups", LocalDisk::new("storage/app/backups"));

    filesystems
}
