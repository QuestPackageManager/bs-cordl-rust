use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassGraphicsSettingsPresetsSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassGraphicsSettingsPresetsSO", feature = "BloomPrePassGraphicsSettingsPresetsSO")]
    class BloomPrePassGraphicsSettingsPresetsSO: crate::GlobalNamespace::NamedPresetsSO, marker = UnityObject {
        fields {
            pub _presets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassGraphicsSettingsPresetsSO_Preset>>>,
        }
        types {
            #[cfg(feature = "BloomPrePassGraphicsSettingsPresetsSO+Preset")]
            pub Preset = crate::GlobalNamespace::BloomPrePassGraphicsSettingsPresetsSO_Preset;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_namedPresets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedPreset>>>;
            inst fn get_presets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BloomPrePassGraphicsSettingsPresetsSO_Preset>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassGraphicsSettingsPresetsSO+Preset")]
cordl_type! {
    #[il2cpp("", "BloomPrePassGraphicsSettingsPresetsSO/Preset", feature = "BloomPrePassGraphicsSettingsPresetsSO+Preset")]
    class BloomPrePassGraphicsSettingsPresetsSO_Preset: crate::GlobalNamespace::NamedPreset {
        fields {
            pub bloomPrePassEffect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
