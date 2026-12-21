use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RangeInt")]
cordl_type! {
    #[il2cpp("UnityEngine", "RangeInt", feature = "UnityEngine+RangeInt")]
    struct RangeInt {
        fields {
            pub start: i32,
            pub length: i32,
        }
        methods {
            inst fn _ctor(start: i32, length: i32) = ".ctor";
            inst fn get_end() -> i32;
        }
    }
}
