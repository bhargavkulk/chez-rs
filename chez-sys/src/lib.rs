
mod bindings;

pub use bindings::*;


#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[test]
    fn kernel_version() {
        let version = unsafe { CStr::from_ptr(Skernel_version()) };
        let version = version.to_str().unwrap();
        println!("{version}");
        assert_eq!(version, "10.4.1");
    }
}
