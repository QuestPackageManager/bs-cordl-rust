use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadingRateImage")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadingRateImage", feature = "UnityEngine+Rendering+ShadingRateImage")]
    class ShadingRateImage: __il::Il2CppObject {
        methods {
            static fn GetAllocSizeInternal(pixelWidth: i32, pixelHeight: i32, tileWidth: __il::ByRefMut<i32>, tileHeight: __il::ByRefMut<i32>);
            static fn GetAllocTileSize_Vector2Int0(pixelSize: crate::UnityEngine::Vector2Int) -> crate::UnityEngine::Vector2Int = "GetAllocTileSize";
            static fn GetAllocTileSize_i32_i32_1(pixelWidth: i32, pixelHeight: i32) -> crate::UnityEngine::Vector2Int = "GetAllocTileSize";
        }
    }
}
