use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicSO")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicSO", feature = "BeatmapCharacteristicSO")]
    class BeatmapCharacteristicSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _icon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _descriptionLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _characteristicNameLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _serializedName: __il::Gc<__il::Il2CppString>,
            pub _compoundIdPartName: __il::Gc<__il::Il2CppString>,
            pub _sortingOrder: i32,
            pub _containsRotationEvents: bool,
            pub _requires360Movement: bool,
            pub _numberOfColors: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_characteristicNameLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_compoundIdPartName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_containsRotationEvents() -> bool;
            inst fn get_descriptionLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_numberOfColors() -> i32;
            inst fn get_requires360Movement() -> bool;
            inst fn get_serializedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_sortingOrder() -> i32;
        }
    }
}
