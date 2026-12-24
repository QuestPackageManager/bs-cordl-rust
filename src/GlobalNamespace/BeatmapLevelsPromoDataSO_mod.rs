use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelsPromoDataSO")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsPromoDataSO", feature = "BeatmapLevelsPromoDataSO")]
    class BeatmapLevelsPromoDataSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _promo: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO_BeatmapLevelsPromo>,
        }
        types {
            #[cfg(feature = "BeatmapLevelsPromoDataSO+BeatmapLevelsPromo")]
            pub BeatmapLevelsPromo = crate::GlobalNamespace::BeatmapLevelsPromoDataSO_BeatmapLevelsPromo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_promo() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO_BeatmapLevelsPromo>;
            inst fn set_promo(value: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO_BeatmapLevelsPromo>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelsPromoDataSO+BeatmapLevelsPromo")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsPromoDataSO/BeatmapLevelsPromo", feature = "BeatmapLevelsPromoDataSO+BeatmapLevelsPromo")]
    class BeatmapLevelsPromoDataSO_BeatmapLevelsPromo: __il::Il2CppObject {
        fields {
            pub _promotedBeatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _updatedBeatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _promotedBeatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _updatedBeatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_promotedBeatmapLevelPacks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_promotedBeatmapLevels() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_updatedBeatmapLevelPacks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_updatedBeatmapLevels() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
