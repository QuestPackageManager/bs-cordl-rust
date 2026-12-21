use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EIOBufferMode")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EIOBufferMode")]
    enum EIOBufferMode: i32 {
        Create = 512i32,
        Read = 1i32,
        Write = 2i32,
    }
}
