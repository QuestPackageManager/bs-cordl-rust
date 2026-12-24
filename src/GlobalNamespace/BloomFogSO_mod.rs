use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogSO")]
cordl_type! {
    #[il2cpp("", "BloomFogSO", feature = "BloomFogSO")]
    class BloomFogSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _bloomFogEnabled: bool,
            pub _legacyAutoExposureEnabled: bool,
            pub _transition: f32,
            pub _autoExposureLimit: f32,
            pub _noteSpawnIntensity: f32,
            pub _bloomFogEnabledKeyword: crate::UnityEngine::Rendering::GlobalKeyword,
            pub _defaultFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>,
            pub _transitionFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>,
        }
        consts {
            kBloomFogEnabledKeyword: &'static str = "ENABLE_BLOOM_FOG";
        }
        methods {
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn SetParams(attenuation: f32, offset: f32, heightFogStartY: f32, heightFogHeight: f32, autoExposureLimit: f32, noteSpawnIntensity: f32);
            inst fn Setup(defaultFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>);
            inst fn UpdateKeyword();
            inst fn UpdateShaderParams();
            inst fn _ctor() = ".ctor";
            inst fn get_autoExposureLimit() -> f32;
            inst fn get_bloomFogEnabled() -> bool;
            inst fn get_defaultForParams() -> __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>;
            inst fn get_legacyAutoExposureEnabled() -> bool;
            inst fn get_noteSpawnIntensity() -> f32;
            inst fn get_transition() -> f32;
            inst fn get_transitionFogParams() -> __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>;
            inst fn set_bloomFogEnabled(value: bool);
            inst fn set_defaultForParams(value: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>);
            inst fn set_legacyAutoExposureEnabled(value: bool);
            inst fn set_transition(value: f32);
            inst fn set_transitionFogParams(value: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>);
        }
    }
}
