#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use std::os::raw;

pub type Sint32_t = raw::c_int;
pub type Suint32_t = raw::c_uint;
pub type Sint64_t = raw::c_long;
pub type Suint64_t = raw::c_ulong;
pub type ptr = *mut raw::c_void;
pub type iptr = raw::c_long;
pub type uptr = raw::c_ulong;
pub type xptr = ptr;
pub type string_char = raw::c_uint;
pub type octet = raw::c_uchar;

#[inline(always)]
pub unsafe fn inc_ptr<T: Copy>(x: ptr, by: uptr) -> T {
    unsafe { *(((x as uptr) + by) as *mut T) }
}

macro_rules! predicate {
    ($name:ident, $loc:literal) => {
        #[inline(always)]
        pub fn $name(x: ptr) -> bool {
            x as uptr == $loc
        }
    };

    ($name:ident, $mask:literal, $loc:literal) => {
        #[inline(always)]
        pub fn $name(x: ptr) -> bool {
            (x as uptr) & $mask == $loc
        }
    };

    ($name:ident, $mask1:literal, $loc1:literal, $loc2:literal) => {
        #[inline(always)]
        pub unsafe fn $name(x: ptr) -> bool {
            unsafe { ((x as uptr) & $mask1 == $loc1) && ((inc_ptr::<ptr>(x, 1) as uptr) == $loc2) }
        }
    };

    ($name:ident, $mask1:literal, $loc1:literal, $mask2:literal, $loc2:literal) => {
        #[inline(always)]
        pub unsafe fn $name(x: ptr) -> bool {
            unsafe {
                ((x as uptr) & $mask1 == $loc1)
                    && ((inc_ptr::<ptr>(x, 1) as uptr) & $mask2 == $loc2)
            }
        }
    };
}

predicate!(Sfixnump, 0x7, 0x0);
predicate!(Scharp, 0xFF, 0x16);
predicate!(Snullp, 0x26);
predicate!(Seof_objectp, 0x36);
predicate!(Sbwp_objectp, 0x4E);
predicate!(Sbooleanp, 0xF7, 0x6);
predicate!(Spairp, 0x7, 0x1);
predicate!(Ssymbolp, 0x7, 0x3);
predicate!(Sprocedurep, 0x7, 0x5);
predicate!(Sflonump, 0x7, 0x2);
predicate!(Svectorp, 0x7, 0x7, 0x7, 0x0);
predicate!(Sfxvectorp, 0x7, 0x7, 0xF, 0x3);
predicate!(Sflvectorp, 0x7, 0x7, 0xF, 0xB);
predicate!(Sbytevectorp, 0x7, 0x7, 0x3, 0x1);
predicate!(Sstringp, 0x7, 0x7, 0x7, 0x2);
predicate!(Sstencil_vectorp, 0x7, 0x7, 0x3F, 0xE);
predicate!(Ssystem_stencil_vectorp, 0x7, 0x7, 0x3F, 0x2E);
predicate!(Sany_stencil_vectorp, 0x7, 0x7, 0x1F, 0xE);
predicate!(Sbignump, 0x7, 0x7, 0x1F, 0x6);
predicate!(Sboxp, 0x7, 0x7, 0xFF, 0x1E);
predicate!(Sinexactnump, 0x7, 0x7, 0x36);
predicate!(Sexactnump, 0x7, 0x7, 0x56);
predicate!(Sratnump, 0x7, 0x7, 0x16);
predicate!(Sinputportp, 0x7, 0x7, 0x1FF, 0x1DE);
predicate!(Soutputportp, 0x7, 0x7, 0x2FF, 0x2DE);
predicate!(Srecordp, 0x7, 0x7, 0x7, 0x7);

#[inline(always)]
pub fn Sfixnum_value(x: ptr) -> iptr {
    (x as iptr) / 8
}
#[inline(always)]
pub fn Schar_value(x: ptr) -> string_char {
    ((x as uptr) >> 8) as string_char
}
#[inline(always)]
pub fn Sboolean_value(x: ptr) -> bool {
    x != Sfalse
}
#[inline(always)]
pub unsafe fn Scar(x: ptr) -> ptr {
    unsafe { inc_ptr(x, 7) }
}
#[inline(always)]
pub unsafe fn Scdr(x: ptr) -> ptr {
    unsafe { inc_ptr(x, 15) }
}
#[inline(always)]
pub unsafe fn Sflonum_value(x: ptr) -> raw::c_double {
    unsafe { inc_ptr(x, 6) }
}
#[inline(always)]
pub unsafe fn Svector_length(x: ptr) -> iptr {
    unsafe { (inc_ptr::<uptr>(x, 1) >> 4) as iptr }
}
#[inline(always)]
pub unsafe fn Svector_ref(x: ptr, i: iptr) -> ptr {
    unsafe { inc_ptr(x, 9 + i as uptr * size_of::<ptr>() as uptr) }
}
#[inline(always)]
pub unsafe fn Sfxvector_length(x: ptr) -> iptr {
    unsafe { (inc_ptr::<uptr>(x, 1) >> 4) as iptr }
}
#[inline(always)]
pub unsafe fn Sfxvector_ref(x: ptr, i: iptr) -> ptr {
    unsafe { inc_ptr(x, 9 + i as uptr * size_of::<ptr>() as uptr) }
}
#[inline(always)]
pub unsafe fn Sflvector_length(x: ptr) -> iptr {
    unsafe { (inc_ptr::<uptr>(x, 1) >> 4) as iptr }
}
#[inline(always)]
pub unsafe fn Sflvector_ref(x: ptr, i: iptr) -> raw::c_double {
    unsafe { inc_ptr(x, 9 + i as uptr * size_of::<raw::c_double>() as uptr) }
}
#[inline(always)]
pub unsafe fn Sbytevector_length(x: ptr) -> iptr {
    unsafe { (inc_ptr::<uptr>(x, 1) >> 3) as iptr }
}
#[inline(always)]
pub unsafe fn Sbytevector_u8_ref(x: ptr, i: iptr) -> octet {
    unsafe { *Sbytevector_data(x).add(i as usize) }
}
#[inline(always)]
/// Returns a pointer into the bytevector. Keep the object locked while using the pointer.
pub unsafe fn Sbytevector_data(x: ptr) -> *mut octet {
    x.cast::<octet>().wrapping_add(9)
}
#[inline(always)]
pub unsafe fn Sstring_length(x: ptr) -> iptr {
    unsafe { ((inc_ptr::<iptr>(x, 1) as uptr) >> 4) as iptr }
}
#[inline(always)]
pub unsafe fn Sstring_ref(x: ptr, i: iptr) -> string_char {
    unsafe { inc_ptr::<string_char>(x, 9 + i as uptr * size_of::<string_char>() as uptr) >> 8 }
}
#[inline(always)]
pub unsafe fn Sunbox(x: ptr) -> ptr {
    unsafe { inc_ptr(x, 9) }
}
#[inline(always)]
pub fn Spopcount(x: uptr) -> raw::c_int {
    x.count_ones() as raw::c_int
}
#[inline(always)]
pub unsafe fn Sstencil_vector_length(x: ptr) -> raw::c_int {
    unsafe { Spopcount(inc_ptr::<uptr>(x, 1) >> 6) }
}
#[inline(always)]
pub unsafe fn Sstencil_vector_ref(x: ptr, i: iptr) -> ptr {
    unsafe { inc_ptr(x, 9 + i as uptr * size_of::<ptr>() as uptr) }
}
unsafe extern "C" {
    pub fn Sinteger_value(arg1: ptr) -> iptr;
}
#[inline(always)]
pub unsafe fn Sunsigned_value(x: ptr) -> uptr {
    unsafe { Sinteger_value(x) as uptr }
}
unsafe extern "C" {
    pub fn Sinteger32_value(arg1: ptr) -> Sint32_t;
}
#[inline(always)]
pub unsafe fn Sunsigned32_value(x: ptr) -> Suint32_t {
    unsafe { Sinteger32_value(x) as Suint32_t }
}
unsafe extern "C" {
    pub fn Sinteger64_value(arg1: ptr) -> Sint64_t;
}
#[inline(always)]
pub unsafe fn Sunsigned64_value(x: ptr) -> Suint64_t {
    unsafe { Sinteger64_value(x) as Suint64_t }
}
unsafe extern "C" {
    pub fn Stry_integer_value(x: ptr, out: *mut iptr, msg: *mut *const raw::c_char) -> raw::c_int;
    pub fn Stry_integer32_value(
        x: ptr,
        out: *mut Sint32_t,
        msg: *mut *const raw::c_char,
    ) -> raw::c_int;
    pub fn Stry_integer64_value(
        x: ptr,
        out: *mut Sint64_t,
        msg: *mut *const raw::c_char,
    ) -> raw::c_int;
    pub fn Stry_unsigned_value(x: ptr, out: *mut uptr, msg: *mut *const raw::c_char) -> raw::c_int;
    pub fn Stry_unsigned32_value(
        x: ptr,
        out: *mut Suint32_t,
        msg: *mut *const raw::c_char,
    ) -> raw::c_int;
    pub fn Stry_unsigned64_value(
        x: ptr,
        out: *mut Suint64_t,
        msg: *mut *const raw::c_char,
    ) -> raw::c_int;
}

unsafe extern "C" {
    pub fn Sset_box(arg1: ptr, arg2: ptr);
}
unsafe extern "C" {
    pub fn Sset_car(arg1: ptr, arg2: ptr);
}
unsafe extern "C" {
    pub fn Sset_cdr(arg1: ptr, arg2: ptr);
}
#[inline(always)]
pub unsafe fn Sstring_set(x: ptr, i: iptr, c: string_char) {
    unsafe {
        *x.cast::<u8>()
            .wrapping_add(9)
            .cast::<string_char>()
            .add(i as usize) = (Schar(c) as uptr) as string_char
    }
}
#[inline(always)]
pub unsafe fn Sfxvector_set(x: ptr, i: iptr, n: ptr) {
    unsafe { *x.cast::<u8>().wrapping_add(9).cast::<ptr>().add(i as usize) = n }
}
#[inline(always)]
pub unsafe fn Sflvector_set(x: ptr, i: iptr, n: raw::c_double) {
    unsafe {
        *x.cast::<u8>()
            .wrapping_add(9)
            .cast::<raw::c_double>()
            .add(i as usize) = n
    }
}
#[inline(always)]
pub unsafe fn Sbytevector_u8_set(x: ptr, i: iptr, n: octet) {
    unsafe { *Sbytevector_data(x).add(i as usize) = n }
}
unsafe extern "C" {
    pub fn Svector_set(arg1: ptr, arg2: iptr, arg3: ptr);
}

#[inline(always)]
pub const fn Sfixnum(x: iptr) -> ptr {
    ((x * 8) as uptr) as ptr
}
#[inline(always)]
pub const fn Schar(x: string_char) -> ptr {
    ((x << 8 | 0x16) as uptr) as ptr
}
pub const Snil: ptr = 0x26 as ptr;
pub const Strue: ptr = 0xE as ptr;
pub const Sfalse: ptr = 0x6 as ptr;
#[inline(always)]
pub const fn Sboolean(x: bool) -> ptr {
    if x { Strue } else { Sfalse }
}
pub const Sbwp_object: ptr = 0x4E as ptr;
pub const Seof_object: ptr = 0x36 as ptr;
pub const Svoid: ptr = 0x2E as ptr;
unsafe extern "C" {
    pub fn Scons(arg1: ptr, arg2: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sstring_to_symbol(arg1: *const raw::c_char) -> ptr;
}
unsafe extern "C" {
    pub fn Ssymbol_to_string(arg1: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sflonum(arg1: f64) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_vector(arg1: iptr, arg2: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_fxvector(arg1: iptr, arg2: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_flvector(arg1: iptr, arg2: raw::c_double) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_bytevector(arg1: iptr, arg2: raw::c_int) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_string(arg1: iptr, arg2: raw::c_int) -> ptr;
}
unsafe extern "C" {
    pub fn Smake_uninitialized_string(arg1: iptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sstring(arg1: *const raw::c_char) -> ptr;
}
unsafe extern "C" {
    pub fn Sstring_of_length(arg1: *const raw::c_char, arg2: iptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sstring_utf8(arg1: *const raw::c_char, arg2: iptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sbox(arg1: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sinteger(arg1: iptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sunsigned(arg1: uptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sinteger32(arg1: raw::c_int) -> ptr;
}
unsafe extern "C" {
    pub fn Sunsigned32(arg1: raw::c_uint) -> ptr;
}
unsafe extern "C" {
    pub fn Sinteger64(arg1: raw::c_long) -> ptr;
}
unsafe extern "C" {
    pub fn Sunsigned64(arg1: raw::c_ulong) -> ptr;
}

#[inline(always)]
pub unsafe fn Srecord_uniform_ref(x: ptr, i: iptr) -> ptr {
    unsafe { inc_ptr(x, 9 + i as uptr * size_of::<ptr>() as uptr) }
}
unsafe extern "C" {
    pub fn Srecord_type(x: ptr) -> ptr;
    pub fn Srecord_type_parent(x: ptr) -> ptr;
    pub fn Srecord_type_uniformp(x: ptr) -> raw::c_int;
    pub fn Srecord_type_size(x: ptr) -> uptr;
}

unsafe extern "C" {
    pub fn Stop_level_value(arg1: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sset_top_level_value(arg1: ptr, arg2: ptr);
}
unsafe extern "C" {
    pub fn Slock_object(arg1: ptr);
}
unsafe extern "C" {
    pub fn Sunlock_object(arg1: ptr);
}
unsafe extern "C" {
    pub fn Slocked_objectp(arg1: ptr) -> raw::c_int;
}
unsafe extern "C" {
    pub fn Sforeign_symbol(arg1: *const raw::c_char, arg2: *mut raw::c_void);
}
unsafe extern "C" {
    pub fn Sregister_symbol(arg1: *const raw::c_char, arg2: *mut raw::c_void);
}

unsafe extern "C" {
    pub fn Scall0(arg1: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Scall1(arg1: ptr, arg2: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Scall2(arg1: ptr, arg2: ptr, arg3: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Scall3(arg1: ptr, arg2: ptr, arg3: ptr, arg4: ptr) -> ptr;
}
unsafe extern "C" {
    pub fn Sinitframe(arg1: iptr);
}
unsafe extern "C" {
    pub fn Sput_arg(arg1: iptr, arg2: ptr);
}
unsafe extern "C" {
    pub fn Scall(arg1: ptr, arg2: iptr) -> ptr;
}
#[inline(always)]
pub unsafe fn Sforeign_callable_entry_point(x: ptr) -> Option<unsafe extern "C" fn()> {
    let entry = x.cast::<u8>().wrapping_add(65);
    Some(unsafe { std::mem::transmute::<*mut u8, unsafe extern "C" fn()>(entry) })
}
#[inline(always)]
pub unsafe fn Sforeign_callable_code_object(x: unsafe extern "C" fn()) -> ptr {
    ((x as usize) - 65) as ptr
}

unsafe extern "C" {
    pub fn Skernel_version() -> *const raw::c_char;
}
unsafe extern "C" {
    pub fn Sretain_static_relocation();
}
unsafe extern "C" {
    pub fn Sset_verbose(arg1: raw::c_int);
}
unsafe extern "C" {
    pub fn Sscheme_init(arg1: Option<unsafe extern "C" fn()>);
}
unsafe extern "C" {
    pub fn Sregister_boot_file(arg1: *const raw::c_char);
}
unsafe extern "C" {
    pub fn Sregister_boot_file_fd(arg1: *const raw::c_char, fd: raw::c_int);
}
unsafe extern "C" {
    pub fn Sregister_boot_executable_relative_file(
        execpath: *const raw::c_char,
        name: *const raw::c_char,
    );
    pub fn Sregister_boot_relative_file(name: *const raw::c_char);
    pub fn Sregister_boot_file_fd_region(
        name: *const raw::c_char,
        fd: raw::c_int,
        offset: iptr,
        len: iptr,
        close_after: raw::c_int,
    );
    pub fn Sregister_boot_file_bytes(name: *const raw::c_char, data: *mut raw::c_void, len: iptr);
}
unsafe extern "C" {
    pub fn Sregister_heap_file(arg1: *const raw::c_char);
}
unsafe extern "C" {
    pub fn Scompact_heap();
}
unsafe extern "C" {
    pub fn Ssave_heap(arg1: *const raw::c_char, arg2: raw::c_int);
}
unsafe extern "C" {
    pub fn Sbuild_heap(arg1: *const raw::c_char, arg2: Option<unsafe extern "C" fn()>);
}
nsafe extern "C" {
    pub fn Senable_expeditor(arg1: *const raw::c_char);
}
unsafe extern "C" {
    pub fn Sscheme_start(arg1: raw::c_int, arg2: *mut *const raw::c_char) -> raw::c_int;
}
unsafe extern "C" {
    pub fn Sscheme_script(
        arg1: *const raw::c_char,
        arg2: raw::c_int,
        arg3: *mut *const raw::c_char,
    ) -> raw::c_int;
}
unsafe extern "C" {
    pub fn Sscheme_program(
        arg1: *const raw::c_char,
        arg2: raw::c_int,
        arg3: *mut *const raw::c_char,
    ) -> raw::c_int;
}
unsafe extern "C" {
    pub fn Sscheme_deinit();
}
unsafe extern "C" {
    pub fn Sscheme_register_signal_registerer(f: Option<unsafe extern "C" fn(raw::c_int)>);
}
