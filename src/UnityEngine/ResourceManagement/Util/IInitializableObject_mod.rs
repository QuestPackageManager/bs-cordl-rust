use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+IInitializableObject")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "IInitializableObject", feature = "UnityEngine+ResourceManagement+Util+IInitializableObject")]
    interface IInitializableObject, contract = IInitializableObject_Methods {
        methods {
            virtual(0) fn Initialize(id: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> bool;
            virtual(1) fn InitializeAsync(rm: __il::Gc<crate::UnityEngine::ResourceManagement::ResourceManager>, id: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<bool>;
        }
    }
}
