use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Matrix3x4f")]
cordl_type! {
    #[il2cpp("UnityEngine", "Matrix3x4f", feature = "UnityEngine+Matrix3x4f")]
    struct Matrix3x4f {
        fields {
            pub m_Data: crate::UnityEngine::Matrix3x4f__m_Data_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+Matrix3x4f+_m_Data_e__FixedBuffer")]
            pub _m_Data_e__FixedBuffer = crate::UnityEngine::Matrix3x4f__m_Data_e__FixedBuffer;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Matrix3x4f+_m_Data_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "Matrix3x4f/<m_Data>e__FixedBuffer", feature = "UnityEngine+Matrix3x4f+_m_Data_e__FixedBuffer")]
    struct Matrix3x4f__m_Data_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<44, u8>,
        }
    }
}
