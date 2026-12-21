use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+GeometryHolder")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "GeometryHolder", feature = "UnityEngine+LowLevelPhysics+GeometryHolder")]
    struct GeometryHolder {
        fields {
            pub m_Data: crate::UnityEngine::LowLevelPhysics::GeometryHolder__m_Data_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics+GeometryHolder+_m_Data_e__FixedBuffer")]
            pub _m_Data_e__FixedBuffer = crate::UnityEngine::LowLevelPhysics::GeometryHolder__m_Data_e__FixedBuffer;
        }
        methods {
            inst fn As<T>() -> T;
            inst fn get_Type() -> crate::UnityEngine::LowLevelPhysics::GeometryType;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+GeometryHolder+_m_Data_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "GeometryHolder/<m_Data>e__FixedBuffer", feature = "UnityEngine+LowLevelPhysics+GeometryHolder+_m_Data_e__FixedBuffer")]
    struct GeometryHolder__m_Data_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<44, u8>,
        }
    }
}
