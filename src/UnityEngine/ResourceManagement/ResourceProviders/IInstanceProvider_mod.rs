use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+IInstanceProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "IInstanceProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+IInstanceProvider")]
    interface IInstanceProvider, contract = IInstanceProvider_Methods {
        methods {
            virtual(0) fn ProvideInstance(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, prefabHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters) -> __il::Gc<crate::UnityEngine::GameObject>;
            virtual(1) fn ReleaseInstance(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, instance: __il::Gc<crate::UnityEngine::GameObject>);
        }
    }
}
