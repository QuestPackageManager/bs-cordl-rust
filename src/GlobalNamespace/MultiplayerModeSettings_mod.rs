use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerModeSettings")]
cordl_type! {
    #[il2cpp("", "MultiplayerModeSettings", feature = "MultiplayerModeSettings")]
    class MultiplayerModeSettings: __il::Il2CppObject {
        fields {
            pub createServerPlayersCount: i32,
            pub quickPlayBeatmapDifficulty: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub quickPlaySongPackMaskSerializedName: __il::Gc<__il::Il2CppString>,
            pub quickPlayEnableLevelSelection: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
