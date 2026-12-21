use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+AssetLoadMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "AssetLoadMode")]
    enum AssetLoadMode: i32 {
        AllPackedAssetsAndDependencies = 1i32,
        RequestedAssetAndDependencies = 0i32,
    }
}
