use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Downsampling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Downsampling")]
    enum Downsampling: i32 {
        None = 0i32,
        _2xBilinear = 1i32,
        _4xBilinear = 3i32,
        _4xBox = 2i32,
    }
}
