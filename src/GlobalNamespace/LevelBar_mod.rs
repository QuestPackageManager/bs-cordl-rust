use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelBar")]
cordl_type! {
    #[il2cpp("", "LevelBar", feature = "LevelBar")]
    class LevelBar: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _songArtworkImageView: __il::Gc<crate::HMUI::ImageView>,
            pub _songNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _authorNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _showSongSubName: bool,
            pub _singleLineSongInfoContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _multiLineSongInfoContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _multiLineSongNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _multiLineAuthorNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _showDifficultyAndCharacteristic: bool,
            pub _difficultyText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _characteristicIconImageView: __il::Gc<crate::HMUI::ImageView>,
            pub _useArtworkBackground: bool,
            pub _artworkBackgroundImage: __il::Gc<crate::HMUI::ImageView>,
            pub _defaultArtworkImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetupData(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Setup_BeatmapKey0(beatmapKey: crate::GlobalNamespace::BeatmapKey) = "Setup";
            inst fn Setup_BeatmapLevel_BeatmapDifficulty_BeatmapCharacteristic1(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) = "Setup";
            inst fn _ctor() = ".ctor";
            inst fn set_hide(value: bool);
        }
    }
}
