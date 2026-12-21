use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+CachedFileProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "CachedFileProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+CachedFileProvider")]
    class CachedFileProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase {
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+CachedFileProvider+InternalOp")]
            pub InternalOp = crate::UnityEngine::ResourceManagement::ResourceProviders::CachedFileProvider_InternalOp;
        }
        methods {
            ctor fn New();
            virtual(17) fn Provide(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+CachedFileProvider+InternalOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "CachedFileProvider/InternalOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+CachedFileProvider+InternalOp")]
    class CachedFileProvider_InternalOp: __il::Il2CppObject {
        fields {
            pub m_Provider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::CachedFileProvider>,
            pub m_RequestOperation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>,
            pub m_RequestQueueOperation: __il::Gc<crate::UnityEngine::ResourceManagement::WebRequestQueueOperation>,
            pub m_PI: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle,
            pub m_IgnoreFailures: bool,
            pub m_Complete: bool,
            pub m_Timeout: i32,
            pub m_CachePath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetPercentComplete() -> f32;
            ctor fn New();
            inst fn RequestOperation_completed(op: __il::Gc<crate::UnityEngine::AsyncOperation>);
            virtual(4) fn SendWebRequest(remotePath: __il::Gc<__il::Il2CppString>, cachePath: __il::Gc<__il::Il2CppString>);
            inst fn Start(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle, rawProvider: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceProviders::CachedFileProvider>);
            inst fn WaitForCompletionHandler() -> bool;
            inst fn _SendWebRequest_b__12_0(asyncOperation: __il::Gc<crate::UnityEngine::Networking::UnityWebRequestAsyncOperation>) = "<SendWebRequest>b__12_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
