use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceTexture2D")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceTexture2D", feature = "UnityEngine+AddressableAssets+AssetReferenceTexture2D")]
    class AssetReferenceTexture2D: crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::UnityEngine::Texture2D>> {
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
