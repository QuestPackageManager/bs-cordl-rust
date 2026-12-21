use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_KawaseBloomMainEffectSO")]
cordl_type! {
    #[il2cpp("", "KawaseBloomMainEffectSO", feature = "KawaseBloomMainEffectSO")]
    class KawaseBloomMainEffectSO: crate::GlobalNamespace::MainEffectSO {
        fields {
            pub _kawaseBlurRenderer: __il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO>,
            pub _mainEffectShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _bloomIntensity: f32,
            pub _bloomIterations: i32,
            pub _bloomBoost: f32,
            pub _bloomAlphaWeights: f32,
            pub _bloomTextureWidth: i32,
            pub _baseColorBoost: f32,
            pub _baseColorBoostThreshold: f32,
            pub _mainEffectMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn LazyInitializeMaterials();
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(5) fn PreRender();
            virtual(6) fn Render(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, fade: f32);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
