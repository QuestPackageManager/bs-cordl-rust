use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoPostProcessMainEffectSO")]
cordl_type! {
    #[il2cpp("", "NoPostProcessMainEffectSO", feature = "NoPostProcessMainEffectSO")]
    class NoPostProcessMainEffectSO: crate::GlobalNamespace::MainEffectSO {
        fields {
            pub _fadeShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _setAlphaShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _baseColorBoost: f32,
            pub _baseColorBoostThreshold: f32,
            pub _fadeMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _setAlphaMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub clearScreenAlpha: bool,
        }
        methods {
            inst fn DrawFadeQuad(alpha: f32);
            inst fn DrawSetAlphaQuad();
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(7) fn PostRender(fade: f32);
            virtual(5) fn PreRender();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
