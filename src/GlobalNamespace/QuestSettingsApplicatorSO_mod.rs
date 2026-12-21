use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuestSettingsApplicatorSO")]
cordl_type! {
    #[il2cpp("", "QuestSettingsApplicatorSO", feature = "QuestSettingsApplicatorSO")]
    class QuestSettingsApplicatorSO: crate::GlobalNamespace::SettingsApplicatorSO {
        methods {
            virtual(5) fn ApplyGraphicSettings(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, sceneType: crate::GlobalNamespace::SceneType);
            ctor fn New();
            static fn _ApplyGraphicSettings_g__ConvertProcessorPerformanceLevel_0_0(settings: crate::BeatSaber::Settings::QuestSettings_SuggestedPerformanceLevel, result: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_ProcessorPerformanceLevel>) -> bool = "<ApplyGraphicSettings>g__ConvertProcessorPerformanceLevel|0_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
