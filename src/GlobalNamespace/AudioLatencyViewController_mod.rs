use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioLatencyViewController")]
cordl_type! {
    #[il2cpp("", "AudioLatencyViewController", feature = "AudioLatencyViewController")]
    class AudioLatencyViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _setupCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _volumeSettingsList: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _ambientSettingsList: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _overrideAudioLatencyToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _slider: __il::Gc<crate::HMUI::RangeValuesTextSlider>,
            pub _visualMetronome: __il::Gc<crate::GlobalNamespace::VisualMetronome>,
            pub _disabledAlpha: f32,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAmbientVolumeChanged(_cordl__: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, newValue: f32);
            inst fn HandleOverrideAudioLatencyToggleValueChanged(isOn: bool);
            inst fn HandleVolumeChanged(_cordl__: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, newValue: f32);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn RefreshVisuals(overrideAudioLatencyIsEnabled: bool);
            inst fn SliderValueDidChange(slider: __il::Gc<crate::HMUI::RangeValuesTextSlider>, value: f32);
            inst fn _ctor() = ".ctor";
        }
    }
}
