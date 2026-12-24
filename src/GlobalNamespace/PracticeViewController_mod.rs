use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PracticeViewController")]
cordl_type! {
    #[il2cpp("", "PracticeViewController", feature = "PracticeViewController")]
    class PracticeViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _songStartSlider: __il::Gc<crate::HMUI::TimeSlider>,
            pub _speedSlider: __il::Gc<crate::HMUI::PercentSlider>,
            pub _playButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _loader: __il::Gc<crate::UnityEngine::GameObject>,
            pub _value: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _enabledColor: crate::UnityEngine::Color,
            pub _disabledColor: crate::UnityEngine::Color,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _perceivedLoudnessPerLevelModel: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessPerLevelModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub didPressPlayButtonEvent: __il::Gc<crate::System::Action>,
            pub _practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>,
            pub _currentPlayingStartTime: f32,
            pub _maxStartSongTime: f32,
            pub _songLength: f32,
            pub _getAudioClipTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _audioClip: __il::Gc<crate::UnityEngine::AudioClip>,
        }
        consts {
            kMinValueChangeToInstantPlayPreview: f32 = 3f32;
        }
        methods {
            inst fn CancelSongLoading();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn GetSongTime() -> f32;
            inst fn HandlePlayButtonPressed();
            inst fn HandleSongStartSliderValueDidChange(slider: __il::Gc<crate::HMUI::RangeValuesTextSlider>, value: f32);
            inst fn Init(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn LoadSong(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn PlayPreview();
            inst fn SetLoader(loading: bool);
            inst fn SetSongLength(songLength: f32);
            inst fn _ctor() = ".ctor";
            inst fn add_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_practiceSettings() -> __il::Gc<crate::GlobalNamespace::PracticeSettings>;
            inst fn remove_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
