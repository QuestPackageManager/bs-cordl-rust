use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+SDF+MeshToSDFBaker")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.SDF", "MeshToSDFBaker", feature = "UnityEngine+VFX+SDF+MeshToSDFBaker")]
    class MeshToSDFBaker: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RayMaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub m_SignMaps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub m_RenderTextureViews: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub m_CounterBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_AccumCounterBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_TrianglesInVoxels: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_TrianglesUV: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_TmpBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_AccumSumBlocks: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_SumBlocksBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_InSumBlocksBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_SumBlocksAdditional: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_IndicesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_VerticesBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_VerticesOutBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_CoordFlipBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_AabbBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_VertexBufferOffset: i32,
            pub m_ThreadGroupSize: i32,
            pub m_SignPassesCount: i32,
            pub m_InOutThreshold: f32,
            pub m_Material: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub m_WorldToClip: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ProjMat: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ViewMat: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_nStepsJFA: i32,
            pub m_Kernels: __il::Gc<crate::UnityEngine::VFX::SDF::MeshToSDFBaker_Kernels>,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_OwnsMesh: bool,
            pub m_textureVoxel: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_textureVoxelBis: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_DistanceTexture: __il::Gc<crate::UnityEngine::RenderTexture>,
            pub m_bufferVoxel: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub m_computeShader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_maxResolution: i32,
            pub m_MaxExtent: f32,
            pub m_SdfOffset: f32,
            pub nTriangles: i32,
            pub m_SizeBox: crate::UnityEngine::Vector3,
            pub m_Center: crate::UnityEngine::Vector3,
            pub m_Cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_OwnsCommandBuffer: bool,
            pub m_IsDisposed: bool,
            pub m_Dimensions: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_OffsetRayMap: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_MinBoundsExtended: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_MaxBoundsExtended: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_RayMapUseCounter: i32,
            pub m_RuntimeResources: __il::Gc<crate::UnityEngine::VFX::VFXRuntimeResources>,
        }
        types {
            #[cfg(feature = "UnityEngine+VFX+SDF+MeshToSDFBaker+Kernels")]
            pub Kernels = crate::UnityEngine::VFX::SDF::MeshToSDFBaker_Kernels;
            #[cfg(feature = "UnityEngine+VFX+SDF+MeshToSDFBaker+ShaderProperties")]
            pub ShaderProperties = crate::UnityEngine::VFX::SDF::MeshToSDFBaker_ShaderProperties;
        }
        methods {
            inst fn BakeSDF();
            inst fn BuildGeometry();
            inst fn ClearRenderTexturesAndBuffers();
            inst fn ComputeOrthographicWorldToClip(pos: crate::UnityEngine::Vector3, rot: crate::UnityEngine::Quaternion, width: f32, height: f32, near: f32, far: f32, proj: __il::ByRefMut<crate::UnityEngine::Matrix4x4>, view: __il::ByRefMut<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Matrix4x4;
            inst fn CreateGraphicsBufferIfNeeded(gb: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>, length: i32, stride: i32);
            inst fn CreateRenderTextureIfNeeded(rt: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>, rtDesc: crate::UnityEngine::RenderTextureDescriptor);
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn FirstDraw();
            inst fn GenerateRayMap();
            inst fn GetActualBoxSize() -> crate::UnityEngine::Vector3;
            inst fn GetGridSize() -> crate::UnityEngine::Vector3Int;
            inst fn GetRayMapBis(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetRayMapPrincipal(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetSignMapBis(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetSignMapPrincipal(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetTextureVoxelBis(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetTextureVoxelPrincipal(step: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn GetThreadGroupsCount(nbThreads: i32, threadCountPerGroup: i32) -> crate::UnityEngine::Vector2Int;
            inst fn GetTotalVoxelCount() -> i32;
            inst fn Init();
            inst fn InitCommandBuffer();
            inst fn InitGeometryBuffers(upperBoundCount: i32);
            inst fn InitMeshBuffers();
            static fn InitMeshFromList(meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, transforms: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>) -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn InitPrefixSumBuffers();
            inst fn InitSizeBox();
            inst fn InitTextures();
            inst fn JFA();
            inst fn LoadRuntimeResources();
            ctor fn New_List_1_List_1_i32_f32_CommandBuffer2(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, transforms: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            ctor fn New_Mesh__cordl_bool_i32_f32_CommandBuffer0(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, ownsMesh: bool, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            ctor fn New_Mesh_i32_f32_CommandBuffer1(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn PerformDistanceTransformWinding();
            inst fn PrefixSumCount();
            inst fn Reinit_List_1_List_1_i32_f32_2(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, transforms: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>, signPassesCount: i32, threshold: f32, sdfOffset: f32) = "Reinit";
            inst fn Reinit_Mesh__cordl_bool_i32_f32_0(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, ownsMesh: bool, signPassesCount: i32, threshold: f32, sdfOffset: f32) = "Reinit";
            inst fn Reinit_Mesh_i32_f32_1(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, signPassesCount: i32, threshold: f32, sdfOffset: f32) = "Reinit";
            inst fn ReleaseBuffersAndTextures();
            inst fn ReleaseGraphicsBuffer(gb: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>);
            inst fn ReleaseMeshIfOwned();
            inst fn ReleaseRenderTexture(rt: __il::ByRefMut<__il::Gc<crate::UnityEngine::RenderTexture>>);
            inst fn SecondDraw();
            inst fn SetParameters(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, signPassesCount: i32, threshold: f32, sdfOffset: f32);
            inst fn SignPass();
            inst fn SurfaceClosing();
            inst fn UpdateCameras();
            inst fn _ctor_List_1_List_1_i32_f32_CommandBuffer2(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, meshes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Mesh>>>, transforms: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Matrix4x4>>, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = ".ctor";
            inst fn _ctor_Mesh__cordl_bool_i32_f32_CommandBuffer0(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, ownsMesh: bool, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = ".ctor";
            inst fn _ctor_Mesh_i32_f32_CommandBuffer1(sizeBox: crate::UnityEngine::Vector3, center: crate::UnityEngine::Vector3, maxRes: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, signPassesCount: i32, threshold: f32, sdfOffset: f32, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = ".ctor";
            inst fn get_SdfTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            inst fn iDivUp(a: i32, b: i32) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+SDF+MeshToSDFBaker+Kernels")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.SDF", "MeshToSDFBaker/Kernels", feature = "UnityEngine+VFX+SDF+MeshToSDFBaker+Kernels")]
    class MeshToSDFBaker_Kernels: __il::Il2CppObject {
        fields {
            pub inBucketSum: i32,
            pub blockSums: i32,
            pub finalSum: i32,
            pub toTextureNormalized: i32,
            pub copyTextures: i32,
            pub jfa: i32,
            pub distanceTransform: i32,
            pub copyBuffers: i32,
            pub generateRayMapLocal: i32,
            pub rayMapScanX: i32,
            pub rayMapScanY: i32,
            pub rayMapScanZ: i32,
            pub signPass6Rays: i32,
            pub signPassNeighbors: i32,
            pub toBlockSumBuffer: i32,
            pub clearTexturesAndBuffers: i32,
            pub copyToBuffer: i32,
            pub generateTrianglesUV: i32,
            pub conservativeRasterization: i32,
            pub chooseDirectionTriangleOnly: i32,
            pub surfaceClosing: i32,
        }
        methods {
            ctor fn New(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            inst fn _ctor(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+VFX+SDF+MeshToSDFBaker+ShaderProperties")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.SDF", "MeshToSDFBaker/ShaderProperties", feature = "UnityEngine+VFX+SDF+MeshToSDFBaker+ShaderProperties")]
    class MeshToSDFBaker_ShaderProperties: __il::Il2CppObject {}
}
