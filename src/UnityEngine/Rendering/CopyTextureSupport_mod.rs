use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CopyTextureSupport")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CopyTextureSupport")]
    enum CopyTextureSupport: i32 {
        Basic = 1i32,
        Copy3D = 2i32,
        DifferentTypes = 4i32,
        None = 0i32,
        RTToTexture = 16i32,
        TextureToRT = 8i32,
    }
}
