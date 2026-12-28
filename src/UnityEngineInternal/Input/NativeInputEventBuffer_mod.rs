use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeInputEventBuffer")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeInputEventBuffer", feature = "UnityEngineInternal+Input+NativeInputEventBuffer")]
    struct NativeInputEventBuffer, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        accessors {
            safe fn eventBuffer, set_eventBuffer: __il::Gc<__il::Il2CppObject> = 0x0;
            safe fn eventCount, set_eventCount: i32 = 0x8;
            safe fn sizeInBytes, set_sizeInBytes: i32 = 0xc;
            safe fn capacityInBytes, set_capacityInBytes: i32 = 0x10;
        }
    }
}
