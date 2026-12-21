use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CameraLateLatchMatrixType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CameraLateLatchMatrixType")]
    enum CameraLateLatchMatrixType: i32 {
        InverseView = 1i32,
        InverseViewProjection = 3i32,
        View = 0i32,
        ViewProjection = 2i32,
    }
}
