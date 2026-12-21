use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourcesAPIInternal")]
cordl_type! {
    #[il2cpp("UnityEngine", "ResourcesAPIInternal", feature = "UnityEngine+ResourcesAPIInternal")]
    class ResourcesAPIInternal: __il::Il2CppObject {
        methods {
            static fn FindObjectsOfTypeAll(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn FindShaderByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Shader>;
            static fn FindShaderByName_Injected(name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn Load(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object>;
            static fn LoadAll(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn LoadAll_Injected(path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            static fn Load_Injected(path: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, systemTypeInstance: __il::Gc<crate::System::Type>) -> crate::System::IntPtr;
            static fn UnloadAsset(assetToUnload: __il::Gc<crate::UnityEngine::Object>);
            static fn UnloadAsset_Injected(assetToUnload: crate::System::IntPtr);
        }
    }
}
