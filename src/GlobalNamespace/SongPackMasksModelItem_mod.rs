use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPackMasksModelItem")]
cordl_type! {
    #[il2cpp("", "SongPackMasksModelItem", feature = "SongPackMasksModelItem")]
    class SongPackMasksModelItem: __il::Il2CppObject {
        fields {
            pub _type: crate::GlobalNamespace::SongPackDataType,
            pub _serializedName: __il::Gc<__il::Il2CppString>,
            pub _beatmapLevelPackId: __il::Gc<__il::Il2CppString>,
            pub _includeTags: crate::GlobalNamespace::PackDefinitionSO_Tags,
            pub _excludeTags: crate::GlobalNamespace::PackDefinitionSO_Tags,
        }
        methods {
            inst fn GetSongPackMask(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) -> crate::GlobalNamespace::SongPackMask;
            ctor fn New();
            inst fn SelectBeatSaberPackIds(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn _ctor() = ".ctor";
            inst fn get_containsMultiplePacks() -> bool;
            inst fn get_serializedName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
