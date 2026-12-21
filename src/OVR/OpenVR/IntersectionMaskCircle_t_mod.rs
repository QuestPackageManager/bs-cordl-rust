use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IntersectionMaskCircle_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IntersectionMaskCircle_t", feature = "OVR+OpenVR+IntersectionMaskCircle_t")]
    struct IntersectionMaskCircle_t {
        fields {
            pub m_flCenterX: f32,
            pub m_flCenterY: f32,
            pub m_flRadius: f32,
        }
    }
}
