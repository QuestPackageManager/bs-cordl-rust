use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceSprite")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceSprite", feature = "UnityEngine+AddressableAssets+AssetReferenceSprite")]
    class AssetReferenceSprite: crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::UnityEngine::Sprite>> {
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            virtual(21) fn ValidateAsset(path: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
