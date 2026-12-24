use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+BeatAvatarSystemSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter", "BeatAvatarSystemSettings", feature = "BeatSaber+BeatAvatarAdapter+BeatAvatarSystemSettings")]
    class BeatAvatarSystemSettings: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _avatarGameplayPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
            pub _avatarResultsPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
            pub _avatarHologramPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
            pub _avatarEditorPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
            pub _avatarSelectionViewPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
            pub _avatarForUnityEditorPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_avatarEditorPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
            inst fn get_avatarForUnityEditorPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
            inst fn get_avatarGameplayPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
            inst fn get_avatarHologramPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
            inst fn get_avatarResultsPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
            inst fn get_avatarSelectionViewPrefab() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>;
        }
    }
}
