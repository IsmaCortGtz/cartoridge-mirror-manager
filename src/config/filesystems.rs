use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let mirror_root: String = env
        .get("MIRROR_STORAGE_ROOT")
        .unwrap_or_else(|| "storage/app/mirror".to_owned());

    filesystems.add_disk("mirror", LocalDisk::new(mirror_root));

    filesystems
}
