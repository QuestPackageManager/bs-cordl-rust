use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Math")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Math", feature = "TMPro+TMP_Math")]
    class TMP_Math: __il::Il2CppObject {
        consts {
            FLOAT_MAX: f32 = 32767f32;
            FLOAT_MIN: f32 = -32767f32;
            FLOAT_UNSET: f32 = -32767f32;
            INT_UNSET: i32 = -32767i32;
            _cordl_INT_MAX: i32 = 2147483647i32;
            _cordl_INT_MIN: i32 = -2147483647i32;
        }
        methods {
            static fn Approximately(a: f32, b: f32) -> bool;
            static fn _cordl_Mod(a: i32, b: i32) -> i32 = "Mod";
        }
    }
}
