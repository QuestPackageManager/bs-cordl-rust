use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectGraphicsSettingsPresetsSO")]
cordl_type! {
    #[il2cpp("", "MainEffectGraphicsSettingsPresetsSO", feature = "MainEffectGraphicsSettingsPresetsSO")]
    class MainEffectGraphicsSettingsPresetsSO: crate::GlobalNamespace::NamedPresetsSO, marker = UnityObject {
        fields {
            pub _presets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MainEffectGraphicsSettingsPresetsSO_Preset>>>,
        }
        types {
            #[cfg(feature = "MainEffectGraphicsSettingsPresetsSO+Preset")]
            pub Preset = crate::GlobalNamespace::MainEffectGraphicsSettingsPresetsSO_Preset;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_namedPresets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedPreset>>>;
            inst fn get_presets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MainEffectGraphicsSettingsPresetsSO_Preset>>>;
        }
    }
}
#[cfg(feature = "cordl_class_MainEffectGraphicsSettingsPresetsSO+Preset")]
cordl_type! {
    #[il2cpp("", "MainEffectGraphicsSettingsPresetsSO/Preset", feature = "MainEffectGraphicsSettingsPresetsSO+Preset")]
    class MainEffectGraphicsSettingsPresetsSO_Preset: crate::GlobalNamespace::NamedPreset {
        fields {
            pub mainEffect: __il::Gc<crate::GlobalNamespace::MainEffectSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
