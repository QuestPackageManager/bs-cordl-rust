use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderHapticFeedbackInteractionEffect")]
cordl_type! {
    #[il2cpp("", "SliderHapticFeedbackInteractionEffect", feature = "SliderHapticFeedbackInteractionEffect")]
    class SliderHapticFeedbackInteractionEffect: crate::GlobalNamespace::SliderInteractionEffect, marker = UnityObject {
        fields {
            pub _hapticPreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _saberType: crate::GlobalNamespace::SaberType,
        }
        consts {
            kVibrationSaberInteractionParamThreshold: f32 = 0.2f32;
        }
        methods {
            virtual(6) fn EndEffect();
            ctor fn New();
            virtual(4) fn Start();
            virtual(5) fn StartEffect(saberInteractionParam: f32);
            inst fn Update();
            inst fn Vibrate();
            inst fn _ctor() = ".ctor";
        }
    }
}
