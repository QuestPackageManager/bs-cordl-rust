use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "VROverlayIntersectionMaskPrimitive_t", feature = "OVR+OpenVR+VROverlayIntersectionMaskPrimitive_t")]
    struct VROverlayIntersectionMaskPrimitive_t {
        fields {
            pub m_nPrimitiveType: crate::OVR::OpenVR::EVROverlayIntersectionMaskPrimitiveType,
            pub m_Primitive: crate::OVR::OpenVR::VROverlayIntersectionMaskPrimitive_Data_t,
        }
    }
}
