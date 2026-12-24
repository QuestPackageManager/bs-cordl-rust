use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_KawaseBlurRendererSO")]
cordl_type! {
    #[il2cpp("", "KawaseBlurRendererSO", feature = "KawaseBlurRendererSO")]
    class KawaseBlurRendererSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _kawaseBlurShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _additiveShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _tintShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _kawaseBlurMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _additiveMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _tintMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _commandBuffersMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _kernels: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<i32>>>>,
            pub _bloomKernels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO_BloomKernel>>>,
            pub _blurTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
        }
        consts {
            kMaxBloomIterations: i32 = 5i32;
        }
        types {
            #[cfg(feature = "KawaseBlurRendererSO+BloomKernel")]
            pub BloomKernel = crate::GlobalNamespace::KawaseBlurRendererSO_BloomKernel;
            #[cfg(feature = "KawaseBlurRendererSO+KernelSize")]
            pub KernelSize = crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize;
            #[cfg(feature = "KawaseBlurRendererSO+Pass")]
            pub Pass = crate::GlobalNamespace::KawaseBlurRendererSO_Pass;
            #[cfg(feature = "KawaseBlurRendererSO+WeightsType")]
            pub WeightsType = crate::GlobalNamespace::KawaseBlurRendererSO_WeightsType;
        }
        methods {
            inst fn AlphaWeights(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn Bloom(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, iterationsStart: i32, iterations: i32, boost: f32, alphaWeights: f32, blurStartWeightsType: crate::GlobalNamespace::KawaseBlurRendererSO_WeightsType, bloomIterationWeights: __il::Gc<__il::Il2CppArray<f32>>);
            inst fn Blur_KawaseBlurRendererSO_KernelSize_i32_0(src: __il::Gc<crate::UnityEngine::Texture>, kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize, downsample: i32) -> __il::Gc<crate::UnityEngine::Texture2D> = "Blur";
            inst fn Blur_RenderTexture_Il2CppArray_f32_i32_i32_i32_f32_f32__cordl_bool__cordl_bool_KawaseBlurRendererSO_WeightsType2(src: __il::Gc<crate::UnityEngine::Texture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, kernel: __il::Gc<__il::Il2CppArray<i32>>, boost: f32, downsample: i32, startIdx: i32, length: i32, alphaWeights: f32, additiveAlpha: f32, additivelyBlendToDest: bool, gammaCorrection: bool, blurStartWeightsType: crate::GlobalNamespace::KawaseBlurRendererSO_WeightsType) = "Blur";
            inst fn Blur_RenderTexture_KawaseBlurRendererSO_KernelSize_f32_i32_1(src: __il::Gc<crate::UnityEngine::Texture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize, boost: f32, downsample: i32) = "Blur";
            inst fn CreateBlurCommandBuffer(width: i32, height: i32, globalTextureName: __il::Gc<__il::Il2CppString>, kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize, boost: f32) -> __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>;
            inst fn DoubleBlur(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, kernelSize0: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize, boost0: f32, kernelSize1: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize, boost1: f32, secondBlurAlpha: f32, downsample: i32, gammaCorrection: bool);
            inst fn GetBlurKernel(kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize) -> __il::Gc<__il::Il2CppArray<i32>>;
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_KawaseBlurRendererSO+BloomKernel")]
cordl_type! {
    #[il2cpp("", "KawaseBlurRendererSO/BloomKernel", feature = "KawaseBlurRendererSO+BloomKernel")]
    class KawaseBlurRendererSO_BloomKernel: __il::Il2CppObject {
        fields {
            pub kernelSize: crate::GlobalNamespace::KawaseBlurRendererSO_KernelSize,
            pub sharedPartWithNext: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_KawaseBlurRendererSO+KernelSize")]
cordl_type! {
    #[il2cpp("", "KawaseBlurRendererSO/KernelSize")]
    enum KawaseBlurRendererSO_KernelSize: i32 {
        Kernel127 = 5i32,
        Kernel135 = 6i32,
        Kernel143 = 7i32,
        Kernel15 = 1i32,
        Kernel23 = 2i32,
        Kernel35 = 3i32,
        Kernel63 = 4i32,
        Kernel7 = 0i32,
    }
}
#[cfg(feature = "cordl_class_KawaseBlurRendererSO+Pass")]
cordl_type! {
    #[il2cpp("", "KawaseBlurRendererSO/Pass")]
    enum KawaseBlurRendererSO_Pass: i32 {
        AlphaAndDepthWeights = 4i32,
        AlphaWeights = 0i32,
        Blur = 1i32,
        BlurAndAdd = 2i32,
        BlurGamma = 5i32,
        BlurGammaAndAdd = 6i32,
        BlurWithAlphaWeights = 3i32,
    }
}
#[cfg(feature = "cordl_class_KawaseBlurRendererSO+WeightsType")]
cordl_type! {
    #[il2cpp("", "KawaseBlurRendererSO/WeightsType")]
    enum KawaseBlurRendererSO_WeightsType: i32 {
        AlphaAndDepthWeights = 2i32,
        AlphaWeights = 1i32,
        None = 0i32,
    }
}
