use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+AssetReferenceT_1")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "AssetReferenceT`1", feature = "UnityEngine+AddressableAssets+AssetReferenceT_1")]
    class AssetReferenceT_1<TObject>: crate::UnityEngine::AddressableAssets::AssetReference {
        methods {
            virtual(22) fn LoadAssetAsync() -> crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<TObject>;
            ctor fn New(guid: __il::Gc<__il::Il2CppString>);
            virtual(21) fn ValidateAsset_Il2CppString1(mainAssetPath: __il::Gc<__il::Il2CppString>) -> bool = "ValidateAsset";
            virtual(20) fn ValidateAsset_Object0(obj: __il::Gc<crate::UnityEngine::Object>) -> bool = "ValidateAsset";
            inst fn _ctor(guid: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
