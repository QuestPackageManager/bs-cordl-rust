use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+JsonAssetProvider")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "JsonAssetProvider", feature = "UnityEngine+ResourceManagement+ResourceProviders+JsonAssetProvider")]
    class JsonAssetProvider: crate::UnityEngine::ResourceManagement::ResourceProviders::TextDataProvider {
        methods {
            virtual(19) fn Convert(_cordl_type: __il::Gc<crate::System::Type>, text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
