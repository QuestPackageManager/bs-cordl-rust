use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServersFilter")]
cordl_type! {
    #[il2cpp("", "GameServersFilter", feature = "GameServersFilter")]
    class GameServersFilter: __il::Il2CppObject {
        fields {
            pub filterByDifficulty: bool,
            pub filteredDifficulty: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub filterByModifiers: bool,
            pub filteredModifiers: crate::GlobalNamespace::GameplayModifierMask,
            pub filterBySongPacks: bool,
            pub filteredSongPacks: crate::GlobalNamespace::SongPackMask,
            pub showFull: bool,
            pub showProtected: bool,
            pub showInternetGames: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
