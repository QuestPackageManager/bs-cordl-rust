use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HeadsetHapticSettingsSampleController")]
cordl_type! {
    #[il2cpp("", "HeadsetHapticSettingsSampleController", feature = "HeadsetHapticSettingsSampleController")]
    class HeadsetHapticSettingsSampleController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _formattedFloatListSettingsController: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>,
            pub _hapticSamplePlayDelay: f32,
            pub _hapticSampleDuration: f32,
            pub _headHapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _nextHapticSamplePlayTime: f32,
            pub _nextHapticSamplePlayTimeEnd: f32,
        }
        methods {
            inst fn HandleHapticSettingValueDidChange(controller: __il::Gc<crate::GlobalNamespace::FormattedFloatListSettingsController>, newValue: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
