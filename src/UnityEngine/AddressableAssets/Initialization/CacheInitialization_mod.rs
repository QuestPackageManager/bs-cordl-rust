use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+CacheInitialization")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "CacheInitialization", feature = "UnityEngine+AddressableAssets+Initialization+CacheInitialization")]
    class CacheInitialization: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::IInitializableObject,
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+Initialization+CacheInitialization+CacheInitOp")]
            pub CacheInitOp = crate::UnityEngine::AddressableAssets::Initialization::CacheInitialization_CacheInitOp;
        }
        methods {
            inst fn Initialize(id: __il::Gc<__il::Il2CppString>, dataStr: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(6) fn InitializeAsync(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, id: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_RootPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+AddressableAssets+Initialization+CacheInitialization+CacheInitOp"
)]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets.Initialization", "CacheInitialization/CacheInitOp", feature = "UnityEngine+AddressableAssets+Initialization+CacheInitialization+CacheInitOp")]
    class CacheInitialization_CacheInitOp: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationBase_1<bool> {
        implements {
            crate::UnityEngine::ResourceManagement::IUpdateReceiver,
        }
        fields {
            pub m_Callback: __il::Gc<crate::System::Func_1<bool>>,
            pub m_UpdateRequired: bool,
        }
        methods {
            virtual(28) fn Execute();
            inst fn Init(callback: __il::Gc<crate::System::Func_1<bool>>);
            virtual(33) fn InvokeWaitForCompletion() -> bool;
            ctor fn New();
            inst fn Update(unscaledDeltaTime: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
