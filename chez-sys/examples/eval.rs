use chez_sys::*;
use std::ffi::{CStr, CString};

fn main() {
    let petite = CString::new(env!("PETITE_BOOT_PATH")).unwrap();
    let scheme = CString::new(env!("SCHEME_BOOT_PATH")).unwrap();

    unsafe {
        // Initialize the runtime with Chez's default abnormal-exit handler.
        Sscheme_init(None);

        // Register the base Petite boot file first. Chez reads its path as a C string.
        Sregister_boot_file(petite.as_ptr());

        // Register the full Scheme boot file, which adds the native compiler.
        Sregister_boot_file(scheme.as_ptr());

        // Load the registered boot files. No executable path or custom init hook is needed.
        Sbuild_heap(std::ptr::null(), None);

        // Intern a name as a Scheme symbol, then look up its top-level binding.
        let procedure = |name: &CStr| Stop_level_value(Sstring_to_symbol(name.as_ptr()));

        // Look up the procedure that wraps a string in a readable input port.
        let open = procedure(c"open-input-string");

        // Look up the reader, which parses one Scheme datum from an input port.
        let read = procedure(c"read");

        // Look up the evaluator, which runs that datum as a Scheme expression.
        let eval = procedure(c"eval");

        // Make a Scheme string from the source text and open it as an input port.
        let input = Scall1(open, Sstring(c"(+ 1 1)".as_ptr()));

        // Parse the source into a Scheme list containing the symbol + and two numbers.
        let expression = Scall1(read, input);

        // Evaluate the list as a call to + and get back a Scheme value.
        let result = Scall1(eval, expression);

        // Check that the result is a fixnum, a small integer encoded directly in the value.
        assert!(Sfixnump(result));

        // Decode the fixnum into a Rust integer and print it.
        println!("{}", Sfixnum_value(result));

        // Shut down Chez. Don't use its Scheme object handles after this call.
        Sscheme_deinit();
    }
}
