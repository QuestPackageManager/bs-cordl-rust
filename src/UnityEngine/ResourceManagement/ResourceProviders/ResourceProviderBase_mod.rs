use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ResourceProviderBase"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ResourceProviderBase", feature = "UnityEngine+ResourceManagement+ResourceProviders+ResourceProviderBase")]
    class ResourceProviderBase: __il::Il2CppObject, contract = ResourceProviderBase_Methods {
        implements {
            crate::UnityEngine::ResourceManagement::ResourceProviders::IResourceProvider,
            crate::UnityEngine::ResourceManagement::Util::IInitializableObject,
        }
        fields {
            pub m_ProviderId: __il::Gc<__il::Il2CppString>,
            pub m_BehaviourFlags: crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderBehaviourFlags,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+ResourceProviders+ResourceProviderBase+BaseInitAsyncOp")]
            pub BaseInitAsyncOp = crate::UnityEngine::ResourceManagement::ResourceProviders::ResourceProviderBase_BaseInitAsyncOp;
        }
        methods {
            virtual(14) fn CanProvide(t: __il::Gc<crate::System::Type>, location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> bool;
            virtual(16) fn GetDefaultType(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>) -> __il::Gc<crate::System::Type>;
            virtual(13) fn Initialize(id: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(18) fn InitializeAsync(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, id: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>;
            ctor fn New();
            abstract(17) fn Provide(provideHandle: crate::UnityEngine::ResourceManagement::ResourceProviders::ProvideHandle);
            virtual(15) fn Release(location: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceLocations::IResourceLocation>, obj: __il::Gc<__il::Il2CppObject>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_ResourceManagement_ResourceProviders_IResourceProvider_get_BehaviourFlags() -> crate::UnityEngine::ResourceManagement::ResourceProviders::ProviderBehaviourFlags = "UnityEngine.ResourceManagement.ResourceProviders.IResourceProvider.get_BehaviourFlags";
            inst fn _ctor() = ".ctor";
            virtual(12) fn get_ProviderId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ResourceProviderBase+BaseInitAsyncOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ResourceProviderBase/BaseInitAsyncOp", feature = "UnityEngine+ResourceManagement+ResourceProviders+ResourceProviderBase+BaseInitAsyncOp")]
    class ResourceProviderBase_BaseInitAsyncOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<bool> {
        fields {
            pub m_CallBack: __il::Gc<crate::System::Func_1<bool>>,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(callback: __il::Gc<crate::System::Func_1<bool>>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
