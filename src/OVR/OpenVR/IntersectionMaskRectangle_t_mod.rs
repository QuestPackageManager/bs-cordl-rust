use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+IntersectionMaskRectangle_t")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "IntersectionMaskRectangle_t", feature = "OVR+OpenVR+IntersectionMaskRectangle_t")]
    struct IntersectionMaskRectangle_t {
        fields {
            pub m_flTopLeftX: f32,
            pub m_flTopLeftY: f32,
            pub m_flWidth: f32,
            pub m_flHeight: f32,
        }
    }
}
