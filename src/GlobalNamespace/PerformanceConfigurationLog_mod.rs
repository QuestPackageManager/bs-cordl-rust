use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceConfigurationLog")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationLog", feature = "PerformanceConfigurationLog")]
    class PerformanceConfigurationLog: __il::Il2CppObject {
        methods {
            static fn Create(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, playerSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, modifiers: crate::GlobalNamespace::GameplayModifierMask, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>, recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>, stats: __il::Gc<crate::GlobalNamespace::PerformanceConfigurationStats>, warning: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn LogApplicationInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogApplicationState(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogDynamicStates(sb: __il::Gc<crate::System::Text::StringBuilder>, stats: __il::Gc<crate::GlobalNamespace::PerformanceConfigurationStats>);
            static fn LogEntry<T>(sb: __il::Gc<crate::System::Text::StringBuilder>, category: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, value: T);
            static fn LogGraphicsInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogLevelSettings(sb: __il::Gc<crate::System::Text::StringBuilder>, modifiers: crate::GlobalNamespace::GameplayModifierMask, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>);
            static fn LogOculusXrInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogOpenXrInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogOvrInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogPlayerSettings(sb: __il::Gc<crate::System::Text::StringBuilder>, playerSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>);
            static fn LogSettings(sb: __il::Gc<crate::System::Text::StringBuilder>, settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, recPlayState: __il::Gc<crate::BeatSaber::Automation::RecPlayBehaviourState>);
            static fn LogSystemInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
            static fn LogXrInfo(sb: __il::Gc<crate::System::Text::StringBuilder>);
        }
    }
}
