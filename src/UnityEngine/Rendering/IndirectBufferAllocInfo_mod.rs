use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IndirectBufferAllocInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IndirectBufferAllocInfo", feature = "UnityEngine+Rendering+IndirectBufferAllocInfo")]
    struct IndirectBufferAllocInfo {
        fields {
            pub drawAllocIndex: i32,
            pub drawCount: i32,
            pub instanceAllocIndex: i32,
            pub instanceCount: i32,
        }
        methods {
            inst fn GetExtraDrawInfoSlotIndex() -> i32;
            inst fn IsEmpty() -> bool;
            inst fn IsWithinLimits(limits: __il::ByRef<crate::UnityEngine::Rendering::IndirectBufferLimits>) -> bool;
        }
    }
}
