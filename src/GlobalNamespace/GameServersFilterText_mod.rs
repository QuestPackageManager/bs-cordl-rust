use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameServersFilterText")]
cordl_type! {
    #[il2cpp("", "GameServersFilterText", feature = "GameServersFilterText")]
    class GameServersFilterText: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _text: __il::Gc<crate::HMUI::CurvedTextMeshPro>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
            pub _stringBuilder: __il::Gc<crate::System::Text::StringBuilder>,
        }
        consts {
            kAllLevelPacksLocalizationKey: &'static str = "ALL_LEVEL_PACKS";
            kMusicPackLocalizationKey: &'static str = "MUSIC_PACK";
        }
        methods {
            ctor fn New();
            inst fn Setup_BeatmapDifficultyMask_SongPackMask__cordl_bool1(beatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, songPackMask: crate::GlobalNamespace::SongPackMask, visible: bool) = "Setup";
            inst fn Setup_GameServersFilter__cordl_bool0(filter: __il::Gc<crate::GlobalNamespace::GameServersFilter>, visible: bool) = "Setup";
            inst fn _ctor() = ".ctor";
        }
    }
}
