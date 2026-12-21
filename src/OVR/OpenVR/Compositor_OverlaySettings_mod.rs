use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+Compositor_OverlaySettings")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "Compositor_OverlaySettings", feature = "OVR+OpenVR+Compositor_OverlaySettings")]
    struct Compositor_OverlaySettings {
        fields {
            pub _cordl_size: u32,
            pub curved: bool,
            pub antialias: bool,
            pub scale: f32,
            pub distance: f32,
            pub alpha: f32,
            pub uOffset: f32,
            pub vOffset: f32,
            pub uScale: f32,
            pub vScale: f32,
            pub gridDivs: f32,
            pub gridWidth: f32,
            pub gridScale: f32,
            pub transform: crate::OVR::OpenVR::HmdMatrix44_t,
        }
    }
}
