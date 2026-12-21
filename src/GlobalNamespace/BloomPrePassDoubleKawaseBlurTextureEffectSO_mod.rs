use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassDoubleKawaseBlurTextureEffectSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassDoubleKawaseBlurTextureEffectSO", feature = "BloomPrePassDoubleKawaseBlurTextureEffectSO")]
    class BloomPrePassDoubleKawaseBlurTextureEffectSO: crate::GlobalNamespace::BloomPrePassEffectSO, fields_at = 0x2c {
        fields {
            pub _bloom1KernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize,
            pub _bloom1Boost: f32,
            pub _bloom2KernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize,
            pub _bloom2Boost: f32,
            pub _bloom2Alpha: f32,
            pub _downsample: i32,
            pub _gammaCorrection: bool,
            pub _kawaseBlurRenderer: __il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Render(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
        }
    }
}
