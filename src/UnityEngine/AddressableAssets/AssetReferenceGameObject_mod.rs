use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceGameObject")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceGameObject", feature = "UnityEngine+AddressableAssets+AssetReferenceGameObject")]
    class AssetReferenceGameObject: crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::UnityEngine::GameObject>> {
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
