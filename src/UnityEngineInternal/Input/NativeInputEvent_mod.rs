use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeInputEvent")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeInputEvent", feature = "UnityEngineInternal+Input+NativeInputEvent")]
    struct NativeInputEvent, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        accessors {
            unsafe fn _cordl_type, set__cordl_type: crate::UnityEngineInternal::Input::NativeInputEventType = 0x0;
            safe fn sizeInBytes, set_sizeInBytes: u16 = 0x4;
            safe fn deviceId, set_deviceId: u16 = 0x6;
            safe fn _cordl_time, set__cordl_time: f64 = 0x8;
            safe fn eventId, set_eventId: i32 = 0x10;
        }
        consts {
            alignment: i32 = 4i32;
            structSize: i32 = 20i32;
        }
    }
}
