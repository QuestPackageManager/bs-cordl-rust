use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourcesAPI")]
cordl_type! {
    #[il2cpp("UnityEngine", "ResourcesAPI", feature = "UnityEngine+ResourcesAPI")]
    class ResourcesAPI: __il::Il2CppObject {
        methods {
            virtual(4) fn FindObjectsOfTypeAll(systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            virtual(5) fn FindShaderByName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Shader>;
            virtual(6) fn Load(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object>;
            virtual(7) fn LoadAll(path: __il::Gc<__il::Il2CppString>, systemTypeInstance: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>;
            ctor fn New();
            virtual(8) fn UnloadAsset(assetToUnload: __il::Gc<crate::UnityEngine::Object>);
            inst fn _ctor() = ".ctor";
            static fn get_ActiveAPI() -> __il::Gc<crate::UnityEngine::ResourcesAPI>;
            static fn get_overrideAPI() -> __il::Gc<crate::UnityEngine::ResourcesAPI>;
        }
    }
}
