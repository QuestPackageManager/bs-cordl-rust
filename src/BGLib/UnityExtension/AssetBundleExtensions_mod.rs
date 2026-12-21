use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+AssetBundleExtensions")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "AssetBundleExtensions", feature = "BGLib+UnityExtension+AssetBundleExtensions")]
    class AssetBundleExtensions: __il::Il2CppObject {
        methods {
            static fn GetAwaiter_AssetBundleCreateRequest0(assetBundleCreateRequest: __il::Gc<crate::UnityEngine::AssetBundleCreateRequest>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<__il::Gc<crate::UnityEngine::AssetBundle>> = "GetAwaiter";
            static fn GetAwaiter_ResourceRequest1(resourceRequest: __il::Gc<crate::UnityEngine::ResourceRequest>) -> crate::System::Runtime::CompilerServices::TaskAwaiter_1<__il::Gc<crate::UnityEngine::Object>> = "GetAwaiter";
        }
    }
}
