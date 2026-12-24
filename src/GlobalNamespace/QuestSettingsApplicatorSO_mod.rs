use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuestSettingsApplicatorSO")]
cordl_type! {
    #[il2cpp("", "QuestSettingsApplicatorSO", feature = "QuestSettingsApplicatorSO")]
    class QuestSettingsApplicatorSO: crate::GlobalNamespace::SettingsApplicatorSO, marker = UnityObject {
        methods {
            virtual(5) fn ApplyGraphicSettings(settings: __il::ByRef<crate::BeatSaber::Settings::Settings>, sceneType: crate::GlobalNamespace::SceneType);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
