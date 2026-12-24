use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterDataModel")]
cordl_type! {
    #[il2cpp("", "BTSCharacterDataModel", feature = "BTSCharacterDataModel")]
    class BTSCharacterDataModel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _prefabsWithIds: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BTSCharacterDataModel_PrefabWithId>>>,
            pub _animationClipsWithIds: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BTSCharacterDataModel_AnimationClipWithId>>>,
        }
        types {
            #[cfg(feature = "BTSCharacterDataModel+AnimationClipWithId")]
            pub AnimationClipWithId = crate::GlobalNamespace::BTSCharacterDataModel_AnimationClipWithId;
            #[cfg(feature = "BTSCharacterDataModel+PrefabWithId")]
            pub PrefabWithId = crate::GlobalNamespace::BTSCharacterDataModel_PrefabWithId;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_animationClipsWithIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BTSCharacterDataModel_AnimationClipWithId>>>;
            inst fn get_prefabsWithIds() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BTSCharacterDataModel_PrefabWithId>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BTSCharacterDataModel+AnimationClipWithId")]
cordl_type! {
    #[il2cpp("", "BTSCharacterDataModel/AnimationClipWithId", feature = "BTSCharacterDataModel+AnimationClipWithId")]
    class BTSCharacterDataModel_AnimationClipWithId: __il::Il2CppObject {
        fields {
            pub _id: i32,
            pub _animationClipAssetReference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_animationClipAssetReference() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>;
            inst fn get_id() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BTSCharacterDataModel+PrefabWithId")]
cordl_type! {
    #[il2cpp("", "BTSCharacterDataModel/PrefabWithId", feature = "BTSCharacterDataModel+PrefabWithId")]
    class BTSCharacterDataModel_PrefabWithId: __il::Il2CppObject {
        fields {
            pub _id: i32,
            pub _prefabAssetReference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_id() -> i32;
            inst fn get_prefabAssetReference() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReference>;
        }
    }
}
