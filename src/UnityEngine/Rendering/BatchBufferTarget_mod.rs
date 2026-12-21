use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchBufferTarget")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchBufferTarget")]
    enum BatchBufferTarget: i32 {
        ConstantBuffer = 2i32,
        RawBuffer = 1i32,
        Unknown = 0i32,
        UnsupportedByUnderlyingGraphicsApi = -1i32,
    }
}
