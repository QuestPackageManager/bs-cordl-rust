use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VREvent_DualAnalog_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VREvent_DualAnalog_t", feature = "OVR+OpenVR+VREvent_DualAnalog_t")]
    struct VREvent_DualAnalog_t {
        fields {
            pub x: f32,
            pub y: f32,
            pub transformedX: f32,
            pub transformedY: f32,
            pub which: crate::OVR::OpenVR::EDualAnalogWhich,
        }
    }
}
