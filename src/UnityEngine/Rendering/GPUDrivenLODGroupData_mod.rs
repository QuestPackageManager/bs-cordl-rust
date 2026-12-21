use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenLODGroupData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenLODGroupData", feature = "UnityEngine+Rendering+GPUDrivenLODGroupData")]
    struct GPUDrivenLODGroupData {
        fields {
            pub lodGroupID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub lodOffset: crate::Unity::Collections::NativeArray_1<i32>,
            pub lodCount: crate::Unity::Collections::NativeArray_1<i32>,
            pub fadeMode: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::LODFadeMode>,
            pub worldSpaceReferencePoint: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub worldSpaceSize: crate::Unity::Collections::NativeArray_1<f32>,
            pub renderersCount: crate::Unity::Collections::NativeArray_1<i16>,
            pub lastLODIsBillboard: crate::Unity::Collections::NativeArray_1<bool>,
            pub forceLODMask: crate::Unity::Collections::NativeArray_1<u8>,
            pub invalidLODGroupID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub lodRenderersCount: crate::Unity::Collections::NativeArray_1<i16>,
            pub lodScreenRelativeTransitionHeight: crate::Unity::Collections::NativeArray_1<f32>,
            pub lodFadeTransitionWidth: crate::Unity::Collections::NativeArray_1<f32>,
        }
    }
}
