use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceAtlasedSprite")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceAtlasedSprite", feature = "UnityEngine+AddressableAssets+AssetReferenceAtlasedSprite")]
    class AssetReferenceAtlasedSprite: crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::UnityEngine::Sprite>> {
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            virtual(21) fn ValidateAsset_Il2CppString1(path: __il::Gc<__il::Il2CppString>) -> bool = "ValidateAsset";
            virtual(20) fn ValidateAsset_Object0(obj: __il::Gc<crate::UnityEngine::Object>) -> bool = "ValidateAsset";
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
