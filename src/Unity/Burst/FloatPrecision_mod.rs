use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+FloatPrecision")]
cordl_type! {
    #[il2cpp("Unity.Burst", "FloatPrecision")]
    enum FloatPrecision: i32 {
        High = 1i32,
        Low = 3i32,
        Medium = 2i32,
        Standard = 0i32,
    }
}
