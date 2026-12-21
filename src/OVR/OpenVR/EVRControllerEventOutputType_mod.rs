use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRControllerEventOutputType")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRControllerEventOutputType")]
    enum EVRControllerEventOutputType: i32 {
        ControllerEventOutput_OSEvents = 0i32,
        ControllerEventOutput_VREvents = 1i32,
    }
}
