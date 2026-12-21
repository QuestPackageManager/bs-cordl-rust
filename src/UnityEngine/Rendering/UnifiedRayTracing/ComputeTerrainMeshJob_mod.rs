use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeTerrainMeshJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeTerrainMeshJob", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeTerrainMeshJob")]
    struct ComputeTerrainMeshJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub heightmap: crate::Unity::Collections::NativeArray_1<f32>,
            pub holes: crate::Unity::Collections::NativeArray_1<bool>,
            pub width: i32,
            pub height: i32,
            pub heightmapScale: crate::Unity::Mathematics::float3,
            pub positions: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub uvs: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub normals: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub indices: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            static fn CalculateTerrainNormal(heightmap: crate::Unity::Collections::NativeArray_1<f32>, x: i32, y: i32, width: i32, height: i32, scale: crate::Unity::Mathematics::float3) -> crate::Unity::Mathematics::float3;
            inst fn DisposeArrays();
            inst fn Execute(index: i32);
            static fn SampleHeight(x: i32, y: i32, width: i32, height: i32, heightmap: crate::Unity::Collections::NativeArray_1<f32>, scale: f32) -> f32;
        }
    }
}
