use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererCullingOutput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererCullingOutput", feature = "UnityEngine+Rendering+BatchRendererCullingOutput")]
    struct BatchRendererCullingOutput {
        fields {
            pub cullingJobsFence: crate::Unity::Jobs::JobHandle,
            pub localToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub cullingPlanes: __il::Gc<__il::Il2CppObject>,
            pub cullingPlaneCount: i32,
            pub receiverPlaneOffset: i32,
            pub receiverPlaneCount: i32,
            pub cullingSplits: __il::Gc<__il::Il2CppObject>,
            pub cullingSplitCount: i32,
            pub viewType: crate::UnityEngine::Rendering::BatchCullingViewType,
            pub projectionType: crate::UnityEngine::Rendering::BatchCullingProjectionType,
            pub cullingFlags: crate::UnityEngine::Rendering::BatchCullingFlags,
            pub viewID: u64,
            pub cullingLayerMask: u32,
            pub splitExclusionMask: u8,
            pub sceneCullingMask: u64,
            pub drawCommands: __il::Gc<__il::Il2CppObject>,
            pub brgId: u32,
            pub occlusionBuffer: crate::System::IntPtr,
            pub customCullingResult: crate::System::IntPtr,
        }
    }
}
