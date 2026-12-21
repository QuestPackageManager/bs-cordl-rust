use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+InstanceProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "InstanceProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+InstanceProvider")]
    class InstanceProvider: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceProviders::IInstanceProvider,
        }
        fields {
            pub m_InstanceObjectToPrefabHandle: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::GameObject>, crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>>>,
        }
        methods {
            ctor fn New();
            inst fn ProvideInstance(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, prefabHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::UnityEngine::GameObject>>, instantiateParameters: crate::UnityEngine::ResourceManagement::ResourceProviders::InstantiationParameters) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn ReleaseInstance(resourceManager: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, instance: __il::Gc<crate::UnityEngine::GameObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
