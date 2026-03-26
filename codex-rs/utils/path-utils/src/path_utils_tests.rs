#[cfg(unix)]
mod symlinks {
    use super::super::resolve_symlink_write_paths;
    use pretty_assertions::assert_eq;
    use std::os::unix::fs::symlink;

    #[test]
    fn symlink_cycles_fall_back_to_root_write_path() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("a");
        let b = dir.path().join("b");

        symlink(&b, &a)?;
        symlink(&a, &b)?;

        let resolved = resolve_symlink_write_paths(&a)?;

        assert_eq!(resolved.read_path, None);
        assert_eq!(resolved.write_path, a);
        Ok(())
    }
}

#[cfg(target_os = "linux")]
mod wsl {
    use super::super::normalize_for_wsl_with_flag;
    use pretty_assertions::assert_eq;
    use std::path::PathBuf;

    #[test]
    fn wsl_mnt_drive_paths_lowercase() {
        let normalized = normalize_for_wsl_with_flag(PathBuf::from("/mnt/C/Users/Dev"), true);

        assert_eq!(normalized, PathBuf::from("/mnt/c/users/dev"));
    }

    #[test]
    fn wsl_non_drive_paths_unchanged() {
        let path = PathBuf::from("/mnt/cc/Users/Dev");
        let normalized = normalize_for_wsl_with_flag(path.clone(), true);

        assert_eq!(normalized, path);
    }

    #[test]
    fn wsl_non_mnt_paths_unchanged() {
        let path = PathBuf::from("/home/Dev");
        let normalized = normalize_for_wsl_with_flag(path.clone(), true);

        assert_eq!(normalized, path);
    }
}

mod native_workdir {
    use super::super::normalize_for_native_workdir_with_flag;
    use pretty_assertions::assert_eq;
    use std::path::PathBuf;

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_verbatim_paths_are_simplified() {
        let path = PathBuf::from(r"\\?\D:\c\x\worktrees\2508\swift-base");
        let normalized = normalize_for_native_workdir_with_flag(path, true);

        assert_eq!(
            normalized,
            PathBuf::from(r"D:\c\x\worktrees\2508\swift-base")
        );
    }

    #[test]
    fn non_windows_paths_are_unchanged() {
        let path = PathBuf::from(r"\\?\D:\c\x\worktrees\2508\swift-base");
        let normalized = normalize_for_native_workdir_with_flag(path.clone(), false);

        assert_eq!(normalized, path);
    }
}

#[cfg(unix)]
mod executable_resolution {
    use super::super::resolve_preferred_executable_in_path;
    use pretty_assertions::assert_eq;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::path::PathBuf;

    #[test]
    fn prefers_known_system_path_over_path_lookup() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let preferred_bwrap = write_fake_executable(&dir.path().join("system-bwrap"))?;
        let path_dir = dir.path().join("bin");
        fs::create_dir(&path_dir)?;
        let _path_bwrap = write_fake_executable(&path_dir.join("bwrap"))?;

        let resolved = resolve_preferred_executable_in_path(
            preferred_bwrap.as_path(),
            "bwrap",
            Some(path_dir.as_os_str()),
        );

        assert_eq!(resolved, Some(preferred_bwrap));
        Ok(())
    }

    #[test]
    fn falls_back_to_path_lookup_when_known_system_path_is_missing() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path_dir = dir.path().join("bin");
        fs::create_dir(&path_dir)?;
        let path_bwrap = write_fake_executable(&path_dir.join("bwrap"))?;

        let resolved = resolve_preferred_executable_in_path(
            Path::new("/definitely/not/a/bwrap"),
            "bwrap",
            Some(path_dir.as_os_str()),
        );

        assert_eq!(resolved, Some(path_bwrap));
        Ok(())
    }

    fn write_fake_executable(path: &Path) -> std::io::Result<PathBuf> {
        fs::write(path, "#!/bin/sh\nexit 0\n")?;
        let mut permissions = fs::metadata(path)?.permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path, permissions)?;
        Ok(path.to_path_buf())
    }
}
