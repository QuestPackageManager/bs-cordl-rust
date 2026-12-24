use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentEffectsFilterPresetDropdown")]
cordl_type! {
    #[il2cpp("", "EnvironmentEffectsFilterPresetDropdown", feature = "EnvironmentEffectsFilterPresetDropdown")]
    class EnvironmentEffectsFilterPresetDropdown: crate::GlobalNamespace::ValueDropdownController_1<crate::GlobalNamespace::EnvironmentEffectsFilterPreset>, marker = UnityObject {
        consts {
            kAllEnvironmentEffectsLocalizationKey: &'static str = "PLAYER_SETTINGS_ALL_ENVIRONMENT_EFFECTS";
            kNoEnvironmentEffectsLocalizationKey: &'static str = "PLAYER_SETTINGS_NO_ENVIRONMENT_EFFECTS";
            kStrobeLightsReductionLocalizationKey: &'static str = "PLAYER_SETTINGS_STROBE_LIGHTS_REDUCTION";
        }
        methods {
            virtual(4) fn GetNamedValues() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Tuple_2<crate::GlobalNamespace::EnvironmentEffectsFilterPreset, __il::Gc<__il::Il2CppString>>>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
