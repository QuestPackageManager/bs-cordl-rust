use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SettingsApplicatorSO")]
cordl_type! {
    #[il2cpp("", "SettingsApplicatorSO", feature = "SettingsApplicatorSO")]
    class SettingsApplicatorSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _mirrorRendererGraphicsSettingsPresets: __il::Gc<crate::GlobalNamespace::MirrorRendererGraphicsSettingsPresets>,
            pub _mainEffectGraphicsSettingsPresets: __il::Gc<crate::GlobalNamespace::MainEffectGraphicsSettingsPresetsSO>,
            pub _bloomPrePassGraphicsSettingsPresets: __il::Gc<crate::GlobalNamespace::BloomPrePassGraphicsSettingsPresetsSO>,
            pub _mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>,
            pub _mainEffectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
            pub _bloomPrePassEffectContainer: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectContainerSO>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _audioManager: __il::Gc<crate::GlobalNamespace::AudioManager>,
            pub _xrSystemState: __il::Gc<crate::GlobalNamespace::IXRSystemState>,
            pub roomTransformOffsetDidUpdateEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn ApplyGameSettings(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>);
            virtual(5) fn ApplyGraphicSettings(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, sceneType: crate::GlobalNamespace::SceneType);
            virtual(6) fn ApplyWindowSettings(settings: __il::ByRef<crate::BeatSaber::Settings::WindowSettings>);
            ctor fn New();
            inst fn NotifyRoomTransformOffsetWasUpdated();
            inst fn _ctor() = ".ctor";
            inst fn add_roomTransformOffsetDidUpdateEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_roomTransformOffsetDidUpdateEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
