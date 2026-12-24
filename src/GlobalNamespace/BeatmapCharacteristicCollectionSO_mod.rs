use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicCollectionSO")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicCollectionSO", feature = "BeatmapCharacteristicCollectionSO")]
    class BeatmapCharacteristicCollectionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _beatmapCharacteristics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_allBeatmapCharacteristics() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>;
        }
    }
}
