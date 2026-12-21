use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShadingRateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShadingRateInfo", feature = "UnityEngine+Rendering+ShadingRateInfo")]
    class ShadingRateInfo: __il::Il2CppObject {
        methods {
            static fn GetAvailableFragmentSizes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShadingRateFragmentSize>>;
            static fn GetAvailableFragmentSizes_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetImageTileSize() -> crate::UnityEngine::Vector2Int;
            static fn GetImageTileSize_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector2Int>);
            static fn QueryNativeValue(fragmentSize: crate::UnityEngine::Rendering::ShadingRateFragmentSize) -> u8;
            static fn SupportsPerDrawCall() -> bool;
            static fn SupportsPerImageTile() -> bool;
            static fn get_availableFragmentSizes() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShadingRateFragmentSize>>;
            static fn get_imageTileSize() -> crate::UnityEngine::Vector2Int;
            static fn get_supportsPerDrawCall() -> bool;
            static fn get_supportsPerImageTile() -> bool;
        }
    }
}
