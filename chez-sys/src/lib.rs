mod bindings;

pub use bindings::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, CString, c_int};

    #[test]
    fn kernel_version() {
        let version = unsafe { CStr::from_ptr(Skernel_version()) };
        let version = version.to_str().unwrap();
        println!("{version}");
        assert_eq!(version, "10.4.1");
    }

    #[test]
    fn calls_foreign_callable_entry_point() {
        let petite = CString::new(env!("PETITE_BOOT_PATH")).unwrap();
        let scheme = CString::new(env!("SCHEME_BOOT_PATH")).unwrap();

        unsafe {
            Sscheme_init(None);
            Sregister_boot_file(petite.as_ptr());
            Sregister_boot_file(scheme.as_ptr());
            Sbuild_heap(std::ptr::null(), None);

            let procedure = |name: &CStr| Stop_level_value(Sstring_to_symbol(name.as_ptr()));
            let source = c"(foreign-callable (lambda (x) (- x 7)) (int) int)";
            let input = Scall1(procedure(c"open-input-string"), Sstring(source.as_ptr()));
            let expression = Scall1(procedure(c"read"), input);
            let code = Scall1(procedure(c"eval"), expression);
            Slock_object(code);

            let entry = Sforeign_callable_entry_point(code).unwrap();
            assert_eq!(Sforeign_callable_code_object(entry), code);
            let callback = std::mem::transmute::<
                unsafe extern "C" fn(),
                unsafe extern "C" fn(c_int) -> c_int,
            >(entry);
            assert_eq!(callback(19), 12);

            Sunlock_object(code);
            Sscheme_deinit();
        }
    }
}
