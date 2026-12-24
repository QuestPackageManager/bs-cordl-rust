use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightBakingPersistentSettingsSO")]
cordl_type! {
    #[il2cpp("", "LightBakingPersistentSettingsSO", feature = "LightBakingPersistentSettingsSO")]
    class LightBakingPersistentSettingsSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _settingsApplicator: __il::Gc<crate::GlobalNamespace::SettingsApplicatorSO>,
            pub _reflectionsCount: i32,
            pub _colorFromSchemeAlpha: f32,
            pub _bakedLightEditorColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _bakedLightDataLoaderPrefab: __il::Gc<crate::GlobalNamespace::BakedLightDataLoader>,
            pub _bakedReflectionProbePrefab: __il::Gc<crate::GlobalNamespace::BakedReflectionProbe>,
            pub _lightmapLightsWithIds: __il::Gc<crate::GlobalNamespace::LightmapLightsWithIds>,
            pub _fakeMirrorObjectsInstallerPrefab: __il::Gc<crate::GlobalNamespace::FakeMirrorObjectsInstaller>,
            pub _fakeMirrorSettingsPrefab: __il::Gc<crate::GlobalNamespace::FakeMirrorSettings>,
            pub _defaultDepthOnlyWriteMaterialForFakeMirror: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn ApplySettings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bakedLightDataLoaderPrefab() -> __il::Gc<crate::GlobalNamespace::BakedLightDataLoader>;
            inst fn get_bakedLightEditorColors() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>;
            inst fn get_bakedReflectionProbePrefab() -> __il::Gc<crate::GlobalNamespace::BakedReflectionProbe>;
            inst fn get_colorFromSchemeAlpha() -> f32;
            inst fn get_defaultDepthOnlyWriteMaterialForFakeMirror() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_fakeMirrorObjectsInstallerPrefab() -> __il::Gc<crate::GlobalNamespace::FakeMirrorObjectsInstaller>;
            inst fn get_fakeMirrorSettingsPrefab() -> __il::Gc<crate::GlobalNamespace::FakeMirrorSettings>;
            inst fn get_lightmapLightsWithIds() -> __il::Gc<crate::GlobalNamespace::LightmapLightsWithIds>;
            inst fn get_reflectionsCount() -> i32;
            inst fn set_colorFromSchemeAlpha(value: f32);
            inst fn set_reflectionsCount(value: i32);
        }
    }
}
