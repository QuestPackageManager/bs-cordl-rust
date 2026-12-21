use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VrsShaders")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VrsShaders", feature = "UnityEngine+Rendering+VrsShaders")]
    class VrsShaders: __il::Il2CppObject {
        consts {
            k_DisableTexture2dXArray: &'static str = "DISABLE_TEXTURE2D_X_ARRAY";
            k_KernelTextureCopy: &'static str = "TextureCopy";
            k_KernelTextureReduce: &'static str = "TextureReduce";
            k_TileSizePrefix: &'static str = "VRS_TILE_SIZE_";
            k_YFlip: &'static str = "APPLY_Y_FLIP";
        }
    }
}
