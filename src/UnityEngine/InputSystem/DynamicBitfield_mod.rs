use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+DynamicBitfield")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "DynamicBitfield", feature = "UnityEngine+InputSystem+DynamicBitfield")]
    struct DynamicBitfield {
        fields {
            pub array: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<u64>,
            pub length: i32,
        }
        methods {
            inst fn AnyBitIsSet() -> bool;
            static fn BitCountToULongCount(bitCount: i32) -> i32;
            inst fn ClearBit(bitIndex: i32);
            inst fn SetBit(bitIndex: i32);
            inst fn SetLength(newLength: i32);
            inst fn TestBit(bitIndex: i32) -> bool;
        }
    }
}
