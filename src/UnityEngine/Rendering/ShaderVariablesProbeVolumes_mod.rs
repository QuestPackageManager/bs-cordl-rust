use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderVariablesProbeVolumes")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderVariablesProbeVolumes", feature = "UnityEngine+Rendering+ShaderVariablesProbeVolumes")]
    struct ShaderVariablesProbeVolumes {
        fields {
            pub _Offset_LayerCount: crate::UnityEngine::Vector4,
            pub _MinLoadedCellInEntries_IndirectionEntryDim: crate::UnityEngine::Vector4,
            pub _MaxLoadedCellInEntries_RcpIndirectionEntryDim: crate::UnityEngine::Vector4,
            pub _PoolDim_MinBrickSize: crate::UnityEngine::Vector4,
            pub _RcpPoolDim_XY: crate::UnityEngine::Vector4,
            pub _MinEntryPos_Noise: crate::UnityEngine::Vector4,
            pub _EntryCount_X_XY_LeakReduction: crate::Unity::Mathematics::uint4,
            pub _Biases_NormalizationClamp: crate::UnityEngine::Vector4,
            pub _FrameIndex_Weights: crate::UnityEngine::Vector4,
            pub _ProbeVolumeLayerMask: crate::Unity::Mathematics::uint4,
        }
    }
}
