use std::path::PathBuf;
use std::process::Command;
use std::{env, process};

fn main() {
    let ovmf_dir = PathBuf::from(env::var("OVMF_PATH").unwrap());
    let ovmf_code = ovmf_dir.join("edk2-x86_64-code.fd");

    let mut qemu = Command::new("qemu-system-x86_64");

    qemu.arg("-drive").arg(format!(
        "if=pflash,unit=0,format=raw,file={},readonly=on",
        ovmf_code.display()
    ));

    qemu.arg("-cdrom");
    qemu.arg(env!("ISO"));

    qemu.arg("-device")
        .arg("isa-debug-exit,iobase=0xf4,iosize=0x04");
    qemu.arg("-serial").arg("stdio");

    env::args().skip(1).for_each(|arg| {
        qemu.arg(arg);
    });

    let exit_status = qemu.status().unwrap();
    process::exit(exit_status.code().unwrap_or(1));
}
