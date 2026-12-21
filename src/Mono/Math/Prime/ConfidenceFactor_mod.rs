use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Math+Prime+ConfidenceFactor")]
cordl_type! {
    #[il2cpp("Mono.Math.Prime", "ConfidenceFactor")]
    enum ConfidenceFactor: i32 {
        ExtraHigh = 4i32,
        ExtraLow = 0i32,
        High = 3i32,
        Low = 1i32,
        Medium = 2i32,
        Provable = 5i32,
    }
}
