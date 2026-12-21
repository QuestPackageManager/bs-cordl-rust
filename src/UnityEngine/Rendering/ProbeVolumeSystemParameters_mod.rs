use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeSystemParameters")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeSystemParameters", feature = "UnityEngine+Rendering+ProbeVolumeSystemParameters")]
    struct ProbeVolumeSystemParameters {
        fields {
            pub memoryBudget: crate::UnityEngine::Rendering::ProbeVolumeTextureMemoryBudget,
            pub blendingMemoryBudget: crate::UnityEngine::Rendering::ProbeVolumeBlendingTextureMemoryBudget,
            pub shBands: crate::UnityEngine::Rendering::ProbeVolumeSHBands,
            pub supportScenarios: bool,
            pub supportScenarioBlending: bool,
            pub supportGPUStreaming: bool,
            pub supportDiskStreaming: bool,
            pub probeDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeSamplingDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub probeSamplingDebugTexture: __il::Gc<crate::UnityEngine::Texture>,
            pub probeSamplingDebugMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub offsetDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub fragmentationDebugShader: __il::Gc<crate::UnityEngine::Shader>,
            pub scenarioBlendingShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub streamingUploadShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub sceneData: __il::Gc<crate::UnityEngine::Rendering::ProbeVolumeSceneData>,
            pub supportsRuntimeDebug: bool,
        }
    }
}
