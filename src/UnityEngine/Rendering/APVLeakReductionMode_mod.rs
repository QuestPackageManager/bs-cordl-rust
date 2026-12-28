use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+APVLeakReductionMode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "APVLeakReductionMode")]
    enum APVLeakReductionMode: i32 {
        None = 0i32,
        Performance = 1i32,
        Quality = 2i32,
        ;
        ValidityBased = Performance,
        ValidityAndNormalBased = Quality,
    }
}
