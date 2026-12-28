use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+jvalue")]
cordl_type! {
    #[il2cpp("UnityEngine", "jvalue", feature = "UnityEngine+jvalue")]
    struct jvalue, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u64>,
        }
        accessors {
            unsafe fn z, set_z: bool = 0x0;
            safe fn b, set_b: i8 = 0x0;
            safe fn c, set_c: __il::Il2CppChar = 0x0;
            safe fn s, set_s: i16 = 0x0;
            safe fn i, set_i: i32 = 0x0;
            safe fn j, set_j: i64 = 0x0;
            safe fn f, set_f: f32 = 0x0;
            safe fn d, set_d: f64 = 0x0;
            unsafe fn l, set_l: crate::System::IntPtr = 0x0;
        }
    }
}
