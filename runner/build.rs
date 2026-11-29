use std::fs::{create_dir_all, remove_file};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::{env, io};

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let runner_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let limine_dir = PathBuf::from(env::var("LIMINE_PATH").unwrap());

    let iso_dir = out_dir.join("iso_root");
    create_dir_all(&iso_dir).unwrap();

    let limine_conf = iso_dir.join("limine.conf");
    ensure_symlink(runner_dir.join("limine.conf"), limine_conf).unwrap();

    let boot_dir = iso_dir.join("boot");
    create_dir_all(&boot_dir).unwrap();

    let out_limine_dir = boot_dir.join("limine");
    create_dir_all(&out_limine_dir).unwrap();

    for path in [
        "limine-bios.sys",
        "limine-bios-cd.bin",
        "limine-uefi-cd.bin",
    ] {
        let from = limine_dir.join(path);
        let to = out_limine_dir.join(path);

        ensure_symlink(from, to).unwrap();
    }

    let efi_boot_dir = iso_dir.join("EFI/BOOT");
    create_dir_all(&efi_boot_dir).unwrap();

    for efi_file in ["BOOTX64.EFI", "BOOTIA32.EFI"] {
        ensure_symlink(limine_dir.join(efi_file), efi_boot_dir.join(efi_file)).unwrap();
    }

    let kernel_executable_file = env::var("CARGO_BIN_FILE_JAMES_OS").unwrap();
    let kernel_dest = iso_dir.join("kernel");
    ensure_symlink(&kernel_executable_file, &kernel_dest).unwrap();

    println!("cargo:warning=kernel = {}", kernel_dest.display());

    let output_iso = out_dir.join("james_os.iso");

    let status = std::process::Command::new("xorriso")
        .arg("-as")
        .arg("mkisofs")
        .arg("--follow-links")
        .arg("-b")
        .arg(
            out_limine_dir
                .join("limine-bios-cd.bin")
                .strip_prefix(&iso_dir)
                .unwrap(),
        )
        .arg("-no-emul-boot")
        .arg("-boot-load-size")
        .arg("4")
        .arg("-boot-info-table")
        .arg("--efi-boot")
        .arg(
            out_limine_dir
                .join("limine-uefi-cd.bin")
                .strip_prefix(&iso_dir)
                .unwrap(),
        )
        .arg("-efi-boot-part")
        .arg("--efi-boot-image")
        .arg("--protective-msdos-label")
        .arg(&iso_dir)
        .arg("-o")
        .arg(&output_iso)
        .stderr(Stdio::inherit())
        .stdout(Stdio::inherit())
        .status()
        .unwrap();

    assert!(status.success());

    let status = std::process::Command::new("limine")
        .arg("bios-install")
        .arg(&output_iso)
        .stderr(Stdio::inherit())
        .stdout(Stdio::inherit())
        .status()
        .unwrap();

    assert!(status.success());

    ensure_symlink(&out_dir, runner_dir.join("out_dir")).unwrap();

    let output_iso = output_iso.display();
    println!("cargo:rustc-env=ISO={output_iso}");
}

pub fn ensure_symlink<P: AsRef<Path>, Q: AsRef<Path>>(original: P, link: Q) -> io::Result<()> {
    match remove_file(&link) {
        Ok(()) => Ok(()),
        Err(error) => match error.kind() {
            ErrorKind::NotFound => Ok(()),
            _ => Err(error),
        },
    }?;

    symlink(original, link)?;

    Ok(())
}
