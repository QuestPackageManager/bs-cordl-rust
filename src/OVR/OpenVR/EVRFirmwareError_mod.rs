use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRFirmwareError")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRFirmwareError")]
    enum EVRFirmwareError: i32 {
        Fail = 2i32,
        None = 0i32,
        Success = 1i32,
    }
}
