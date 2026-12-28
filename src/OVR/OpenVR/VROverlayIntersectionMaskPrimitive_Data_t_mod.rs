use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_Data_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayIntersectionMaskPrimitive_Data_t", feature = "OVR+OpenVR+VROverlayIntersectionMaskPrimitive_Data_t")]
    struct VROverlayIntersectionMaskPrimitive_Data_t, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<16, u32>,
        }
        accessors {
            unsafe fn m_Rectangle, set_m_Rectangle: crate::OVR::OpenVR::IntersectionMaskRectangle_t = 0x0;
            unsafe fn m_Circle, set_m_Circle: crate::OVR::OpenVR::IntersectionMaskCircle_t = 0x0;
        }
    }
}
