use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+BundledAssetProvider"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "BundledAssetProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+BundledAssetProvider")]
    class BundledAssetProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase {
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+BundledAssetProvider+InternalOp")]
            pub InternalOp = crate::UnityEngine::ResourceManagement::ResourceProviders::BundledAssetProvider_InternalOp;
        }
        methods {
            ctor fn New();
            virtual(17) fn Provide(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+BundledAssetProvider+InternalOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "BundledAssetProvider/InternalOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+BundledAssetProvider+InternalOp")]
    class BundledAssetProvider_InternalOp: __il::Il2CppObject {
        fields {
            pub m_AssetBundle: __il::Gc<crate::UnityEngine::AssetBundle>,
            pub m_PreloadRequest: __il::Gc<crate::UnityEngine::AssetBundleRequest>,
            pub m_RequestOperation: __il::Gc<crate::UnityEngine::AssetBundleRequest>,
            pub m_Result: __il::Gc<__il::Il2CppObject>,
            pub m_ProvideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle,
            pub subObjectName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn ActionComplete(obj: __il::Gc<crate::UnityEngine::AsyncOperation>);
            inst fn BeginAssetLoad();
            inst fn CompleteOperation();
            inst fn GetArrayResult(allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>);
            inst fn GetAssetResult(asset: __il::Gc<crate::UnityEngine::Object>);
            inst fn GetAssetSubObjectResult(allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>);
            inst fn GetListResult(allAssets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>);
            static fn IsDownloadOnly(results: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>) -> bool;
            static fn LoadBundleFromDependecies<T>(results: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<__il::Il2CppObject>>>) -> T;
            ctor fn New();
            inst fn ProgressCallback() -> f32;
            inst fn Start(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            inst fn WaitForCompletionHandler() -> bool;
            inst fn _Start_b__8_0(operation: __il::Gc<crate::UnityEngine::AsyncOperation>) = "<Start>b__8_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
