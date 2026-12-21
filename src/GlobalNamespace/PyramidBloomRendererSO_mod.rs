use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PyramidBloomRendererSO")]
cordl_type! {
    #[il2cpp("", "PyramidBloomRendererSO", feature = "PyramidBloomRendererSO")]
    class PyramidBloomRendererSO: crate::GlobalNamespace::PersistentScriptableObject {
        fields {
            pub _shader: __il::Gc<crate::UnityEngine::Shader>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _pyramid: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::PyramidBloomRendererSO_Level>>,
            pub kIsScreenspaceEffectKeyword: __il::Gc<__il::Il2CppString>,
            pub kLegacyAutoExposureKeyword: __il::Gc<__il::Il2CppString>,
            pub _legacyAutoExposureGlobalKeyword: crate::UnityEngine::Rendering::GlobalKeyword,
            pub _initialized: bool,
        }
        consts {
            kMaxPyramidSize: i32 = 16i32;
        }
        types {
            #[cfg(feature = "PyramidBloomRendererSO+Level")]
            pub Level = crate::GlobalNamespace::PyramidBloomRendererSO_Level;
            #[cfg(feature = "PyramidBloomRendererSO+Pass")]
            pub Pass = crate::GlobalNamespace::PyramidBloomRendererSO_Pass;
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn RenderBloom__cordl_bool__cordl_bool__cordl_bool0(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, radius: f32, alphaWeights: bool, betterQuality: bool, gammaCorrection: bool, legacyAutoExposure: bool) = "RenderBloom";
            inst fn RenderBloom_f32_f32_f32__cordl_bool_f32_f32_f32_f32_PyramidBloomRendererSO_Pass_PyramidBloomRendererSO_Pass_PyramidBloomRendererSO_Pass_PyramidBloomRendererSO_Pass__cordl_bool__cordl_bool1(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, radius: f32, intensity: f32, autoExposureLimit: f32, downIntensityOffset: f32, uniformPyramidWeights: bool, downsampleOnFirstPass: bool, pyramidWeightsParam: f32, alphaWeights: f32, firstUpsampleBrightness: f32, finalUpsampleBrightness: f32, preFilterPass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, downsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, upsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, finalUpsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, legacyAutoExposure: bool, isScreenspaceEffect: bool) = "RenderBloom";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PyramidBloomRendererSO+Level")]
cordl_type! {
    #[il2cpp("", "PyramidBloomRendererSO/Level", feature = "PyramidBloomRendererSO+Level")]
    struct PyramidBloomRendererSO_Level {
        fields {
            pub down: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub up: __il::Gc<crate::UnityEngine::RenderTexture>,
        }
    }
}
#[cfg(feature = "cordl_class_PyramidBloomRendererSO+Pass")]
cordl_type! {
    #[il2cpp("", "PyramidBloomRendererSO/Pass")]
    enum PyramidBloomRendererSO_Pass: i32 {
        Bilinear = 9i32,
        BilinearGamma = 10i32,
        Downsample13 = 2i32,
        Downsample4 = 3i32,
        DownsampleBilinearGamma = 4i32,
        Prefilter13 = 0i32,
        Prefilter4 = 1i32,
        UpsampleBox = 6i32,
        UpsampleBoxGamma = 8i32,
        UpsampleTent = 5i32,
        UpsampleTentAndACESToneMapping = 12i32,
        UpsampleTentAndACESToneMappingGlobalIntensity = 13i32,
        UpsampleTentAndReinhardToneMapping = 11i32,
        UpsampleTentGamma = 7i32,
    }
}
