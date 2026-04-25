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
    file_system: String,
}

fn format_bytes(bytes: u64, use_si: bool) -> String {
    let mut exponent: u64 = 0;
    let mut final_base = bytes as f64;
    let factor = if use_si { 1000 as f64 } else {1024 as f64 };
    while final_base >= factor {
        exponent += 1;
        final_base /= factor;
    }

    match exponent {
        0 => format!("{:.1}{}", final_base, if use_si { "" } else {""}),
        1 => format!("{:.1}{}", final_base, if use_si { "KB" } else { "KiB" }),
        2 => format!("{:.1}{}", final_base, if use_si { "MB" } else { "MiB" }),
        3 => format!("{:.1}{}", final_base, if use_si { "GB" } else { "GiB" }),
        4 => format!("{:.1}{}", final_base, if use_si { "TB" } else { "TiB" }),
        _ => format!("{:.1}", final_base), 
    }
}

enum WinDfError {
    WindowsError,
}

impl From<Error> for WinDfError {
    fn from(value: Error) -> Self {
        _ = value;
        WinDfError::WindowsError
    }
}

impl DiskInformation {
    fn new(drive: char, show_empty: bool) -> Result<DiskInformation, WinDfError> {
        let mut path = String::from(drive);
        path.push_str(":\\");
        let wide_path: Vec<u16> = OsStr::new(&path).encode_wide().chain(std::iter::once(0)).collect();
        let ptr = PCWSTR(wide_path.as_ptr());
        let mut disk_info = DiskInformation::default();
        let result = unsafe { 
            GetDiskFreeSpaceExW(
                ptr,
                Some(&mut disk_info.free_bytes_available),
                Some(&mut disk_info.number_of_bytes),
                Some(&mut disk_info.total_free) 
            ) 
        };
        match result {
            Ok(_) => {
                disk_info.mounted_on = path;
                disk_info.used_bytes = disk_info.number_of_bytes - disk_info.total_free;
                return Ok(disk_info);
            },
            Err(_) => {
                if show_empty {
                    disk_info.mounted_on = path;
                    disk_info.used_bytes = 0;
                    return Ok(disk_info); 
                } else {
                    return Err(WinDfError::WindowsError);
                }
            }
        };
    }

    fn print_info(&self, use_si: bool) {
        let use_percent: f64 = if self.number_of_bytes == 0 { 
            0 as f64 
        } else {
            (self.used_bytes as f64) / (self.number_of_bytes as f64) * (100 as f64)
        };
        println!(
            "{:<16}{:<10}{:<10}{:<10}{:.1}%", 
            self.mounted_on,
            format_bytes(self.number_of_bytes, use_si),
            format_bytes(self.used_bytes, use_si),
            format_bytes(self.total_free, use_si),
            use_percent, 
        );
    }
}

fn compile_result(info_list: Vec<DiskInformation>, args: CmdArgs) {
    println!(
        "{:<16}{:<10}{:<10}{:<10}{:<8}", 
        "Filesystem", "Size", "Used", "Avail", "Use%"
    );
    info_list.iter().for_each(|e| e.print_info(args.use_si_units));
    if args.total {
        let mut total = DiskInformation {
            free_bytes_available: 0,
            number_of_bytes: 0,
            total_free: 0,
            used_bytes: 0,
            mounted_on: String::from("Total"),
        };

        for info in info_list {
            total.free_bytes_available += info.free_bytes_available;
            total.number_of_bytes += info.number_of_bytes;
            total.total_free += info.total_free;
            total.used_bytes += info.used_bytes;
        }

        total.print_info(args.use_si_units);
    }
} 

fn run(args: CmdArgs) {
    let drives_mask = unsafe { GetLogicalDrives() };
    let mut drives: Vec<char> = Vec::new();
    for i in 0..26 {
        let index = (1 << i) & drives_mask;
        if index != 0 {
            drives.push(('A' as u8 + i as u8) as char);
        }
    }

    let results: Vec<DiskInformation> = drives.
            iter().
            map(|drive| DiskInformation::new(*drive, args.all)).
            filter_map(|result| {
                match result {
                    Ok(info) => Some(info),
                    Err(_) => None,  
                }
            }).
            collect();
        compile_result(results, args);
}

fn main() {
    let args = CmdArgs::parse();
    run(args); 
}
