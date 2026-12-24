use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+IAssetBundleResource"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "IAssetBundleResource", feature = "UnityEngine+ResourceManagement+ResourceProviders+IAssetBundleResource")]
    interface IAssetBundleResource, contract = IAssetBundleResource_Methods {
        methods {
            virtual(0) fn GetAssetBundle() -> __il::Gc<crate::UnityEngine::AssetBundle>;
        }
    }
}
