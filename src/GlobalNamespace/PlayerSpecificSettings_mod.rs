use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerSpecificSettings")]
cordl_type! {
    #[il2cpp("", "PlayerSpecificSettings", feature = "PlayerSpecificSettings")]
    class PlayerSpecificSettings: __il::Il2CppObject {
        fields {
            pub _leftHanded: bool,
            pub _playerHeight: f32,
            pub _automaticPlayerHeight: bool,
            pub _sfxVolume: f32,
            pub _reduceDebris: bool,
            pub _noTextsAndHuds: bool,
            pub _noFailEffects: bool,
            pub _advancedHud: bool,
            pub _autoRestart: bool,
            pub _saberTrailIntensity: f32,
            pub _noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings,
            pub _noteJumpFixedDuration: f32,
            pub _noteJumpStartBeatOffset: f32,
            pub _hideNoteSpawnEffect: bool,
            pub _adaptiveSfx: bool,
            pub _arcsHapticFeedback: bool,
            pub _arcsVisible: crate::GlobalNamespace::ArcVisibilityType,
            pub _environmentEffectsFilterDefaultPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
            pub _environmentEffectsFilterExpertPlusPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset,
            pub _headsetHapticIntensity: f32,
        }
        consts {
            kHeightBucketMeters: f32 = 0.1f32;
        }
        methods {
            inst fn AreValuesEqual(other: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>) -> bool;
            inst fn BucketHeight(heightMeters: f32) -> f32;
            inst fn CopyWith(leftHanded: crate::System::Nullable_1<bool>, playerHeight: crate::System::Nullable_1<f32>, automaticPlayerHeight: crate::System::Nullable_1<bool>, sfxVolume: crate::System::Nullable_1<f32>, reduceDebris: crate::System::Nullable_1<bool>, noTextsAndHuds: crate::System::Nullable_1<bool>, noFailEffects: crate::System::Nullable_1<bool>, advancedHud: crate::System::Nullable_1<bool>, autoRestart: crate::System::Nullable_1<bool>, saberTrailIntensity: crate::System::Nullable_1<f32>, noteJumpDurationTypeSettings: crate::System::Nullable_1<crate::GlobalNamespace::NoteJumpDurationTypeSettings>, noteJumpFixedDuration: crate::System::Nullable_1<f32>, noteJumpStartBeatOffset: crate::System::Nullable_1<f32>, hideNoteSpawnEffect: crate::System::Nullable_1<bool>, adaptiveSfx: crate::System::Nullable_1<bool>, arcsHapticFeedback: crate::System::Nullable_1<bool>, arcsVisible: crate::System::Nullable_1<crate::GlobalNamespace::ArcVisibilityType>, environmentEffectsFilterDefaultPreset: crate::System::Nullable_1<crate::GlobalNamespace::EnvironmentEffectsFilterPreset>, environmentEffectsFilterExpertPlusPreset: crate::System::Nullable_1<crate::GlobalNamespace::EnvironmentEffectsFilterPreset>, headsetHapticIntensity: crate::System::Nullable_1<f32>) -> __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>;
            inst fn GetEnvironmentEffectsFilterPreset(difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> crate::GlobalNamespace::EnvironmentEffectsFilterPreset;
            ctor fn New_0();
            ctor fn New__cordl_bool_f32__cordl_bool_f32__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool_f32_NoteJumpDurationTypeSettings_f32_f32__cordl_bool__cordl_bool__cordl_bool_ArcVisibilityType_EnvironmentEffectsFilterPreset_EnvironmentEffectsFilterPreset_f32_1(leftHanded: bool, playerHeight: f32, automaticPlayerHeight: bool, sfxVolume: f32, reduceDebris: bool, noTextsAndHuds: bool, noFailEffects: bool, advancedHud: bool, autoRestart: bool, saberTrailIntensity: f32, noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings, noteJumpFixedDuration: f32, noteJumpStartBeatOffset: f32, hideNoteSpawnEffect: bool, adaptiveSfx: bool, arcsHapticFeedback: bool, arcsVisible: crate::GlobalNamespace::ArcVisibilityType, environmentEffectsFilterDefaultPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset, environmentEffectsFilterExpertPlusPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset, headsetHapticIntensity: f32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool_f32__cordl_bool_f32__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool_f32_NoteJumpDurationTypeSettings_f32_f32__cordl_bool__cordl_bool__cordl_bool_ArcVisibilityType_EnvironmentEffectsFilterPreset_EnvironmentEffectsFilterPreset_f32_1(leftHanded: bool, playerHeight: f32, automaticPlayerHeight: bool, sfxVolume: f32, reduceDebris: bool, noTextsAndHuds: bool, noFailEffects: bool, advancedHud: bool, autoRestart: bool, saberTrailIntensity: f32, noteJumpDurationTypeSettings: crate::GlobalNamespace::NoteJumpDurationTypeSettings, noteJumpFixedDuration: f32, noteJumpStartBeatOffset: f32, hideNoteSpawnEffect: bool, adaptiveSfx: bool, arcsHapticFeedback: bool, arcsVisible: crate::GlobalNamespace::ArcVisibilityType, environmentEffectsFilterDefaultPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset, environmentEffectsFilterExpertPlusPreset: crate::GlobalNamespace::EnvironmentEffectsFilterPreset, headsetHapticIntensity: f32) = ".ctor";
            inst fn get_adaptiveSfx() -> bool;
            inst fn get_advancedHud() -> bool;
            inst fn get_arcVisibility() -> crate::GlobalNamespace::ArcVisibilityType;
            inst fn get_arcsHapticFeedback() -> bool;
            inst fn get_autoRestart() -> bool;
            inst fn get_automaticPlayerHeight() -> bool;
            inst fn get_environmentEffectsFilterDefaultPreset() -> crate::GlobalNamespace::EnvironmentEffectsFilterPreset;
            inst fn get_environmentEffectsFilterExpertPlusPreset() -> crate::GlobalNamespace::EnvironmentEffectsFilterPreset;
            inst fn get_headsetHapticIntensity() -> f32;
            inst fn get_hideNoteSpawnEffect() -> bool;
            inst fn get_leftHanded() -> bool;
            inst fn get_noFailEffects() -> bool;
            inst fn get_noTextsAndHuds() -> bool;
            inst fn get_noteJumpDurationTypeSettings() -> crate::GlobalNamespace::NoteJumpDurationTypeSettings;
            inst fn get_noteJumpFixedDuration() -> f32;
            inst fn get_noteJumpStartBeatOffset() -> f32;
            inst fn get_playerHeight() -> f32;
            inst fn get_reduceDebris() -> bool;
            inst fn get_saberTrailIntensity() -> f32;
            inst fn get_sfxVolume() -> f32;
        }
    }
}
