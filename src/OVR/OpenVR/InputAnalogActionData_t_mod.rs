use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+InputAnalogActionData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "InputAnalogActionData_t", feature = "OVR+OpenVR+InputAnalogActionData_t")]
    struct InputAnalogActionData_t {
        fields {
            pub bActive: bool,
            pub activeOrigin: u64,
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub deltaX: f32,
            pub deltaY: f32,
            pub deltaZ: f32,
            pub fUpdateTime: f32,
        }
    }
}
