use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+IO+LowLevel+Unsafe+AssetLoadingSubsystem")]
cordl_type! {
    #[il2cpp("Unity.IO.LowLevel.Unsafe", "AssetLoadingSubsystem")]
    enum AssetLoadingSubsystem: i32 {
        Audio = 4i32,
        ContentLoading = 9i32,
        EntitiesScene = 6i32,
        EntitiesStreamBinaryReader = 7i32,
        FileInfo = 8i32,
        Mesh = 3i32,
        Other = 0i32,
        Scripts = 5i32,
        Texture = 1i32,
        VirtualTexture = 2i32,
    }
}
