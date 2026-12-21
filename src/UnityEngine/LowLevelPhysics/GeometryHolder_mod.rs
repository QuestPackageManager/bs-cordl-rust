use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+GeometryHolder")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "GeometryHolder", feature = "UnityEngine+LowLevelPhysics+GeometryHolder")]
    struct GeometryHolder {
        fields {
            pub m_Type: i32,
            pub m_DataStart: u32,
            pub m_FakePointer0: crate::System::IntPtr,
            pub m_FakePointer1: crate::System::IntPtr,
            pub m_Blob: crate::UnityEngine::LowLevelPhysics::GeometryHolder__m_Blob_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+LowLevelPhysics+GeometryHolder+_m_Blob_e__FixedBuffer")]
            pub _m_Blob_e__FixedBuffer = crate::UnityEngine::LowLevelPhysics::GeometryHolder__m_Blob_e__FixedBuffer;
        }
        methods {
            inst fn As<T>() -> T;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+LowLevelPhysics+GeometryHolder+_m_Blob_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.LowLevelPhysics", "GeometryHolder/<m_Blob>e__FixedBuffer", feature = "UnityEngine+LowLevelPhysics+GeometryHolder+_m_Blob_e__FixedBuffer")]
    struct GeometryHolder__m_Blob_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
    }
}
