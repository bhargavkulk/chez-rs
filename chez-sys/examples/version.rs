use chez_sys::Skernel_version;
use std::ffi::CStr;

fn main() {
    let version = unsafe { CStr::from_ptr(Skernel_version()) };
    println!("{}", version.to_str().unwrap());
}
