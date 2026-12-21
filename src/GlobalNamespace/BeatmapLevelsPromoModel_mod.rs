use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelsPromoModel")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsPromoModel", feature = "BeatmapLevelsPromoModel")]
    class BeatmapLevelsPromoModel: __il::Il2CppObject {
        fields {
            pub _promotedBeatmapLevelPacksSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _updatedBeatmapLevelPacksSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _promotedBeatmapLevelsSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
            pub _updatedBeatmapLevelsSet: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn IsBeatmapLevelPackPromoted(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) -> bool;
            inst fn IsBeatmapLevelPackUpdated(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>) -> bool;
            inst fn IsBeatmapLevelPromoted(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> bool;
            inst fn IsBeatmapLevelUpdated(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> bool;
            ctor fn New(promoDataSO: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO>);
            inst fn _ctor(promoDataSO: __il::Gc<crate::GlobalNamespace::BeatmapLevelsPromoDataSO>) = ".ctor";
        }
    }
}
