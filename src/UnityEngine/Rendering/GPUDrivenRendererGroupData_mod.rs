use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUDrivenRendererGroupData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUDrivenRendererGroupData", feature = "UnityEngine+Rendering+GPUDrivenRendererGroupData")]
    struct GPUDrivenRendererGroupData {
        fields {
            pub rendererGroupID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub localBounds: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Bounds>,
            pub lightmapScaleOffset: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector4>,
            pub gameObjectLayer: crate::Unity::Collections::NativeArray_1<i32>,
            pub renderingLayerMask: crate::Unity::Collections::NativeArray_1<u32>,
            pub rendererUserValues: crate::Unity::Collections::NativeArray_1<u32>,
            pub lodGroupID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub lightmapIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub packedRendererData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>,
            pub rendererPriority: crate::Unity::Collections::NativeArray_1<i32>,
            pub meshIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub subMeshStartIndex: crate::Unity::Collections::NativeArray_1<i16>,
            pub materialsOffset: crate::Unity::Collections::NativeArray_1<i32>,
            pub materialsCount: crate::Unity::Collections::NativeArray_1<i16>,
            pub instancesOffset: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesCount: crate::Unity::Collections::NativeArray_1<i32>,
            pub editorData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenRendererEditorData>,
            pub meshLodData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenRendererMeshLodData>,
            pub invalidRendererGroupID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub localToWorldMatrix: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>,
            pub prevLocalToWorldMatrix: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>,
            pub rendererGroupIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub meshID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub meshLodInfo: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenMeshLodInfo>,
            pub subMeshCount: crate::Unity::Collections::NativeArray_1<i16>,
            pub subMeshDescOffset: crate::Unity::Collections::NativeArray_1<i32>,
            pub subMeshDesc: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SubMeshDescriptor>,
            pub materialIndex: crate::Unity::Collections::NativeArray_1<i32>,
            pub materialID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>,
            pub packedMaterialData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub materialFilterFlags: crate::Unity::Collections::NativeArray_1<i32>,
        }
    }
}
