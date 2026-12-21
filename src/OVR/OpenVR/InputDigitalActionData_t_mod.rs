use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+InputDigitalActionData_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "InputDigitalActionData_t", feature = "OVR+OpenVR+InputDigitalActionData_t")]
    struct InputDigitalActionData_t {
        fields {
            pub bActive: bool,
            pub activeOrigin: u64,
            pub bState: bool,
            pub bChanged: bool,
            pub fUpdateTime: f32,
        }
    }
}
