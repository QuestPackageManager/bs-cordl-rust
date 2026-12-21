use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeInputEvent")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeInputEvent", feature = "UnityEngineInternal+Input+NativeInputEvent")]
    struct NativeInputEvent, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        consts {
            alignment: i32 = 4i32;
            structSize: i32 = 20i32;
        }
    }
}
