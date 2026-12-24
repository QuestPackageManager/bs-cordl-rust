use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorRendererGraphicsSettingsPresets")]
cordl_type! {
    #[il2cpp("", "MirrorRendererGraphicsSettingsPresets", feature = "MirrorRendererGraphicsSettingsPresets")]
    class MirrorRendererGraphicsSettingsPresets: crate::GlobalNamespace::NamedPresetsSO, marker = UnityObject {
        fields {
            pub _presets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MirrorRendererGraphicsSettingsPresets_Preset>>>,
        }
        types {
            #[cfg(feature = "MirrorRendererGraphicsSettingsPresets+Preset")]
            pub Preset = crate::GlobalNamespace::MirrorRendererGraphicsSettingsPresets_Preset;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_namedPresets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedPreset>>>;
            inst fn get_presets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MirrorRendererGraphicsSettingsPresets_Preset>>>;
        }
    }
}
#[cfg(feature = "cordl_class_MirrorRendererGraphicsSettingsPresets+Preset")]
cordl_type! {
    #[il2cpp("", "MirrorRendererGraphicsSettingsPresets/Preset", feature = "MirrorRendererGraphicsSettingsPresets+Preset")]
    class MirrorRendererGraphicsSettingsPresets_Preset: crate::GlobalNamespace::NamedPreset {
        fields {
            pub mirrorType: crate::GlobalNamespace::MirrorType,
            pub reflectLayers: crate::UnityEngine::LayerMask,
            pub stereoTextureWidth: i32,
            pub stereoTextureHeight: i32,
            pub monoTextureWidth: i32,
            pub monoTextureHeight: i32,
            pub maxAntiAliasing: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
