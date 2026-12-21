use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PyramidBloomMainEffectSO")]
cordl_type! {
    #[il2cpp("", "PyramidBloomMainEffectSO", feature = "PyramidBloomMainEffectSO")]
    class PyramidBloomMainEffectSO: crate::GlobalNamespace::MainEffectSO {
        fields {
            pub _bloomRenderer: __il::Gc<crate::GlobalNamespace::PyramidBloomRendererSO>,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _fadeShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _mainEffectShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _bloomBlendFactor: f32,
            pub _bloomRadius: f32,
            pub _bloomIntensity: f32,
            pub _downBloomIntensityOffset: f32,
            pub _pyramidWeightsParam: f32,
            pub _alphaWeights: f32,
            pub _preFilterPass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _downsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _upsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _finalUpsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass,
            pub _bloomTextureWidth: i32,
            pub _baseColorBoost: f32,
            pub _baseColorBoostThreshold: f32,
            pub _fadeMaterial: __il::Gc<crate::UnityEngine::Material>,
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
            inst fn get_bloomTextureWidth() -> i32;
            virtual(8) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
