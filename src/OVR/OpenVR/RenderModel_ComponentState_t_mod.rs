use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+RenderModel_ComponentState_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "RenderModel_ComponentState_t", feature = "OVR+OpenVR+RenderModel_ComponentState_t")]
    struct RenderModel_ComponentState_t {
        fields {
            pub mTrackingToComponentRenderModel: crate::OVR::OpenVR::HmdMatrix34_t,
            pub mTrackingToComponentLocal: crate::OVR::OpenVR::HmdMatrix34_t,
            pub uProperties: u32,
        }
    }
}
