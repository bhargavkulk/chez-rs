mod bindings;

pub use bindings::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, CString, c_int};
    use std::sync::Mutex;

    static RUNTIME_LOCK: Mutex<()> = Mutex::new(());

    struct RuntimeGuard;

    impl Drop for RuntimeGuard {
        fn drop(&mut self) {
            unsafe { Sscheme_deinit() };
        }
    }

    fn with_scheme_runtime(run: impl FnOnce()) {
        let _lock = RUNTIME_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let petite = CString::new(env!("PETITE_BOOT_PATH")).unwrap();
        let scheme = CString::new(env!("SCHEME_BOOT_PATH")).unwrap();

        unsafe { Sscheme_init(None) };
        let _runtime = RuntimeGuard;
        unsafe {
            Sregister_boot_file(petite.as_ptr());
            Sregister_boot_file(scheme.as_ptr());
            Sbuild_heap(std::ptr::null(), None);
        }
        run();
    }

    fn procedure(name: &CStr) -> ptr {
        unsafe { Stop_level_value(Sstring_to_symbol(name.as_ptr())) }
    }

    #[test]
    fn kernel_version() {
        let version = unsafe { CStr::from_ptr(Skernel_version()) };
        let version = version.to_str().unwrap();
        println!("{version}");
        assert_eq!(version, "10.4.1");
    }

    #[test]
    fn updated_type_predicates_match_runtime() {
        with_scheme_runtime(|| unsafe {
            let input = Scall1(
                procedure(c"open-input-string"),
                Sstring(c"binding check".as_ptr()),
            );
            assert!(Sinputportp(input));

            let output = Scall0(procedure(c"open-output-string"));
            assert!(Soutputportp(output));

            let boxed = Sbox(Sfixnum(3));
            assert!(Sboxp(boxed));

            let fxvector = Smake_fxvector(1, Sfixnum(3));
            assert!(Sfxvectorp(fxvector));

            let flvector = Smake_flvector(1, 3.0);
            assert!(Sflvectorp(flvector));
            assert!(!Sfxvectorp(flvector));
        });
    }

    #[test]
    fn void_constant_matches_runtime() {
        with_scheme_runtime(|| unsafe {
            let input = Scall1(procedure(c"open-input-string"), Sstring(c"(void)".as_ptr()));
            let expression = Scall1(procedure(c"read"), input);
            let result = Scall1(procedure(c"eval"), expression);
            assert_eq!(result, Svoid);
        });
    }

    #[test]
    fn calls_foreign_callable_entry_point() {
        with_scheme_runtime(|| unsafe {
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
        });
    }
}
