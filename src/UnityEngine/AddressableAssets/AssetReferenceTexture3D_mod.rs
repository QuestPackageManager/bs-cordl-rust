use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceTexture3D")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceTexture3D", feature = "UnityEngine+AddressableAssets+AssetReferenceTexture3D")]
    class AssetReferenceTexture3D: crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::UnityEngine::Texture3D>> {
        methods {
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
