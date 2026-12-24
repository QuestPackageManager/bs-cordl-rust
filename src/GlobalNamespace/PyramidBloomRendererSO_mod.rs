use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PyramidBloomRendererSO")]
cordl_type! {
    #[il2cpp("", "PyramidBloomRendererSO", feature = "PyramidBloomRendererSO")]
    class PyramidBloomRendererSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _shader: __il::Gc<crate::UnityEngine::Shader>,
            pub _material: __il::Gc<crate::UnityEngine::Material>,
            pub _mipDownNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _mipUpNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub kIsScreenspaceEffectKeyword: __il::Gc<__il::Il2CppString>,
            pub kLegacyAutoExposureKeyword: __il::Gc<__il::Il2CppString>,
            pub _isScreenspaceEffectKeyword: crate::UnityEngine::Rendering::LocalKeyword,
            pub _isScreenspaceEffectGlobalKeyword: crate::UnityEngine::Rendering::GlobalKeyword,
            pub _legacyAutoExposureGlobalKeyword: crate::UnityEngine::Rendering::GlobalKeyword,
            pub _initialized: bool,
        }
        consts {
            kMaxPyramidSize: i32 = 16i32;
        }
        types {
            #[cfg(feature = "PyramidBloomRendererSO+Pass")]
            pub Pass = crate::GlobalNamespace::PyramidBloomRendererSO_Pass;
            #[cfg(feature = "PyramidBloomRendererSO+TextureType")]
            pub TextureType = crate::GlobalNamespace::PyramidBloomRendererSO_TextureType;
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn RenderBloom(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, dest: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, tempRTHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>, radius: f32, intensity: f32, autoExposureLimit: f32, downIntensityOffset: f32, uniformPyramidWeights: bool, downsampleOnFirstPass: bool, pyramidWeightsParam: f32, alphaWeights: f32, firstUpsampleBrightness: f32, finalUpsampleBrightness: f32, preFilterPass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, downsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, upsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, finalUpsamplePass: crate::GlobalNamespace::PyramidBloomRendererSO_Pass, legacyAutoExposure: bool, isScreenspaceEffect: bool);
            inst fn SetupTempTextureHandles(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IUnsafeRenderGraphBuilder>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, destDesc: crate::UnityEngine::RenderTextureDescriptor, textureType: crate::GlobalNamespace::PyramidBloomRendererSO_TextureType, radius: f32, downsampleOnFirstPass: bool, textureHandles: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>>);
            inst fn _ctor() = ".ctor";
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
#[cfg(feature = "cordl_class_PyramidBloomRendererSO+TextureType")]
cordl_type! {
    #[il2cpp("", "PyramidBloomRendererSO/TextureType")]
    enum PyramidBloomRendererSO_TextureType: i32 {
        BloomPrePass = 0i32,
        MainEffect = 1i32,
    }
}
