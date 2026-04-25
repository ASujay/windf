use std::{ffi::OsStr, os::windows::ffi::OsStrExt};
use ::windows::{Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives}, core::{Error, PCWSTR}};
use clap::{Parser};

#[derive(Parser)]
#[command(name = "windf", about = "Show disk space usage")]
struct CmdArgs {
    #[arg(short = 'H', help = "Use powers of 1000 instead of 1024")]
    use_si_units: bool,
    #[arg(short = 'T', help = "Show filesystem type")]
    show_type: bool,
    #[arg(short = 'a', help = "Show all drives including empty ones")]
    all: bool,
    #[arg(short, long, help= "Produce a grand total")]
    total: bool
}

#[derive(Default, Debug)]
struct DiskInformation {
    free_bytes_available: u64,
    number_of_bytes: u64,
    total_free: u64,
    used_bytes: u64,
    mounted_on: String,
    grand_total: u64,
}

fn format_bytes(bytes: u64) -> String {
    let mut exponent: u64 = 0;
    let mut final_base = bytes as f64;
    while final_base >= 1024.0 {
        exponent += 1;
        final_base /= 1024.0;
    }

    match exponent {
        0 => format!("{:.1}{}", final_base, "B"),
        1 => format!("{:.1}{}", final_base, "KB"),
        2 => format!("{:.1}{}", final_base, "MB"),
        3 => format!("{:.1}{}", final_base, "GB"),
        4 => format!("{:.1}{}", final_base, "TB"),
        _ => format!("{:.1}", final_base), 
    }
}

enum WinDfError {
    WindowsError(Error),
}

impl From<Error> for WinDfError {
    fn from(value: Error) -> Self {
        WinDfError::WindowsError(value)
    }
}

impl DiskInformation {
    fn new(drive: char) -> Result<DiskInformation, WinDfError> {
        let mut path = String::from(drive);
        path.push_str(":\\");
        let wide_path: Vec<u16> = OsStr::new(&path).encode_wide().chain(std::iter::once(0)).collect();
        let ptr = PCWSTR(wide_path.as_ptr());
        let mut disk_info = DiskInformation::default();
        unsafe { 
            GetDiskFreeSpaceExW(
                ptr,
                Some(&mut disk_info.free_bytes_available),
                Some(&mut disk_info.number_of_bytes),
                Some(&mut disk_info.total_free) 
            ) 
        }?;
        disk_info.mounted_on = path;
        disk_info.used_bytes = disk_info.number_of_bytes - disk_info.total_free;
        Ok(disk_info)
    }

    fn print_info(&self) {
        println!(
            "{:<16}{:<10}{:<10}{:<10}{:.1}%", 
            self.mounted_on,
            format_bytes(self.number_of_bytes),
            format_bytes(self.used_bytes),
            format_bytes(self.total_free),
            ((self.used_bytes as f64) / (self.number_of_bytes as f64) * (100 as f64)) 
        );
    }
}

fn print_result(info_list: Vec<DiskInformation>) {
    println!(
        "{:<16}{:<10}{:<10}{:<10}{:<8}", 
        "Filesystem", "Size", "Used", "Avail", "Use%"
    );
    info_list.iter().for_each(|e| e.print_info());
} 

fn main() {
    let args = CmdArgs::parse();
    let drives_mask = unsafe { GetLogicalDrives() };
    let mut drives: Vec<char> = Vec::new();
    for i in 0..26 {
        let index = (1 << i) & drives_mask;
        if index != 0 {
            drives.push(('A' as u8 + i as u8) as char);
        }
    }

    let drives_info: Result<Vec<DiskInformation>, WinDfError> = drives.iter().map(|drive| DiskInformation::new(*drive)).collect();
    match drives_info {
        Ok(drive_info) => print_result(drive_info),
        Err(err) => {
            match err {
                WinDfError::WindowsError(win_err) => println!("{}", win_err),
            }
        }
    }
}
