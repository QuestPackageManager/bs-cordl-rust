use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+FloatMode")]
cordl_type! {
    #[il2cpp("Unity.Burst", "FloatMode")]
    enum FloatMode: i32 {
        Default = 0i32,
        Deterministic = 2i32,
        Fast = 3i32,
        Strict = 1i32,
    }
}
