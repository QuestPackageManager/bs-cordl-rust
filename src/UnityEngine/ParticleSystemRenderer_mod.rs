use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemRenderer", feature = "UnityEngine+ParticleSystemRenderer")]
    class ParticleSystemRenderer: crate::UnityEngine::Renderer, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+ParticleSystemRenderer+BakeTextureOutput")]
            pub BakeTextureOutput = crate::UnityEngine::ParticleSystemRenderer_BakeTextureOutput;
        }
        methods {
            inst fn AreVertexStreamsEnabled(streams: crate::UnityEngine::ParticleSystemVertexStreams) -> bool;
            inst fn BakeMesh_Camera_ParticleSystemBakeMeshOptions3(mesh: __il::Gc<crate::UnityEngine::Mesh>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeMeshOptions) = "BakeMesh";
            inst fn BakeMesh_Camera__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::Mesh>, camera: __il::Gc<crate::UnityEngine::Camera>, useTransform: bool) = "BakeMesh";
            static fn BakeMesh_Injected(_unity_self: crate::System::IntPtr, mesh: crate::System::IntPtr, camera: crate::System::IntPtr, options: crate::UnityEngine::ParticleSystemBakeMeshOptions);
            inst fn BakeMesh_ParticleSystemBakeMeshOptions2(mesh: __il::Gc<crate::UnityEngine::Mesh>, options: crate::UnityEngine::ParticleSystemBakeMeshOptions) = "BakeMesh";
            inst fn BakeMesh__cordl_bool0(mesh: __il::Gc<crate::UnityEngine::Mesh>, useTransform: bool) = "BakeMesh";
            inst fn BakeTextureInternal(verticesTexture: __il::Gc<crate::UnityEngine::Texture2D>, indicesTexture: __il::Gc<crate::UnityEngine::Texture2D>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>) -> crate::UnityEngine::ParticleSystemRenderer_BakeTextureOutput;
            static fn BakeTextureInternal_Injected(_unity_self: crate::System::IntPtr, verticesTexture: crate::System::IntPtr, indicesTexture: crate::System::IntPtr, camera: crate::System::IntPtr, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>, ret: __il::ByRefMut<crate::UnityEngine::ParticleSystemRenderer_BakeTextureOutput>);
            inst fn BakeTextureNoIndicesInternal(verticesTexture: __il::Gc<crate::UnityEngine::Texture2D>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>) -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn BakeTextureNoIndicesInternal_Injected(_unity_self: crate::System::IntPtr, verticesTexture: crate::System::IntPtr, camera: crate::System::IntPtr, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>) -> crate::System::IntPtr;
            inst fn BakeTexture_ByRefMut_Camera_ParticleSystemBakeTextureOptions3(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, indicesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTexture";
            inst fn BakeTexture_ByRefMut_ParticleSystemBakeTextureOptions2(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, indicesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTexture";
            inst fn BakeTexture_Camera_ParticleSystemBakeTextureOptions1(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTexture";
            inst fn BakeTexture_ParticleSystemBakeTextureOptions0(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTexture";
            inst fn BakeTrailsMesh_Camera_ParticleSystemBakeMeshOptions3(mesh: __il::Gc<crate::UnityEngine::Mesh>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeMeshOptions) = "BakeTrailsMesh";
            inst fn BakeTrailsMesh_Camera__cordl_bool1(mesh: __il::Gc<crate::UnityEngine::Mesh>, camera: __il::Gc<crate::UnityEngine::Camera>, useTransform: bool) = "BakeTrailsMesh";
            static fn BakeTrailsMesh_Injected(_unity_self: crate::System::IntPtr, mesh: crate::System::IntPtr, camera: crate::System::IntPtr, options: crate::UnityEngine::ParticleSystemBakeMeshOptions);
            inst fn BakeTrailsMesh_ParticleSystemBakeMeshOptions2(mesh: __il::Gc<crate::UnityEngine::Mesh>, options: crate::UnityEngine::ParticleSystemBakeMeshOptions) = "BakeTrailsMesh";
            inst fn BakeTrailsMesh__cordl_bool0(mesh: __il::Gc<crate::UnityEngine::Mesh>, useTransform: bool) = "BakeTrailsMesh";
            inst fn BakeTrailsTextureInternal(verticesTexture: __il::Gc<crate::UnityEngine::Texture2D>, indicesTexture: __il::Gc<crate::UnityEngine::Texture2D>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>) -> crate::UnityEngine::ParticleSystemRenderer_BakeTextureOutput;
            static fn BakeTrailsTextureInternal_Injected(_unity_self: crate::System::IntPtr, verticesTexture: crate::System::IntPtr, indicesTexture: crate::System::IntPtr, camera: crate::System::IntPtr, options: crate::UnityEngine::ParticleSystemBakeTextureOptions, indexCount: __il::ByRefMut<i32>, ret: __il::ByRefMut<crate::UnityEngine::ParticleSystemRenderer_BakeTextureOutput>);
            inst fn BakeTrailsTexture_Camera_ParticleSystemBakeTextureOptions1(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, indicesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, camera: __il::Gc<crate::UnityEngine::Camera>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTrailsTexture";
            inst fn BakeTrailsTexture_ParticleSystemBakeTextureOptions0(verticesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, indicesTexture: __il::ByRefMut<__il::Gc<crate::UnityEngine::Texture2D>>, options: crate::UnityEngine::ParticleSystemBakeTextureOptions) -> i32 = "BakeTrailsTexture";
            inst fn DisableVertexStreams(streams: crate::UnityEngine::ParticleSystemVertexStreams);
            inst fn EnableVertexStreams(streams: crate::UnityEngine::ParticleSystemVertexStreams);
            inst fn GetActiveTrailVertexStreams(streams: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystemVertexStream>>);
            static fn GetActiveTrailVertexStreams_Injected(_unity_self: crate::System::IntPtr, streams: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            inst fn GetActiveVertexStreams(streams: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystemVertexStream>>);
            static fn GetActiveVertexStreams_Injected(_unity_self: crate::System::IntPtr, streams: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            inst fn GetEnabledVertexStreams(streams: crate::UnityEngine::ParticleSystemVertexStreams) -> crate::UnityEngine::ParticleSystemVertexStreams;
            inst fn GetMeshWeightings(weightings: __il::Gc<__il::Il2CppArray<f32>>) -> i32;
            static fn GetMeshWeightings_Injected(_unity_self: crate::System::IntPtr, weightings: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>) -> i32;
            inst fn GetMeshes(meshes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Mesh>>>) -> i32;
            static fn GetMeshes_Injected(_unity_self: crate::System::IntPtr, meshes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Mesh>>>) -> i32;
            inst fn Internal_GetEnabledVertexStreams(streams: crate::UnityEngine::ParticleSystemVertexStreams) -> crate::UnityEngine::ParticleSystemVertexStreams;
            inst fn Internal_SetVertexStreams(streams: crate::UnityEngine::ParticleSystemVertexStreams, enabled: bool);
            ctor fn New();
            inst fn SetActiveTrailVertexStreams(streams: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystemVertexStream>>);
            static fn SetActiveTrailVertexStreams_Injected(_unity_self: crate::System::IntPtr, streams: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            inst fn SetActiveVertexStreams(streams: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ParticleSystemVertexStream>>);
            static fn SetActiveVertexStreams_Injected(_unity_self: crate::System::IntPtr, streams: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>);
            inst fn SetMeshWeightings_Il2CppArray1(weightings: __il::Gc<__il::Il2CppArray<f32>>) = "SetMeshWeightings";
            static fn SetMeshWeightings_Injected(_unity_self: crate::System::IntPtr, weightings: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, _cordl_size: i32);
            inst fn SetMeshWeightings_i32_0(weightings: __il::Gc<__il::Il2CppArray<f32>>, _cordl_size: i32) = "SetMeshWeightings";
            inst fn SetMeshes_Il2CppArray1(meshes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Mesh>>>) = "SetMeshes";
            static fn SetMeshes_Injected(_unity_self: crate::System::IntPtr, meshes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Mesh>>>, _cordl_size: i32);
            inst fn SetMeshes_i32_0(meshes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Mesh>>>, _cordl_size: i32) = "SetMeshes";
            inst fn _ctor() = ".ctor";
            inst fn get_activeTrailVertexStreamsCount() -> i32;
            static fn get_activeTrailVertexStreamsCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_activeVertexStreamsCount() -> i32;
            static fn get_activeVertexStreamsCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_alignment() -> crate::UnityEngine::ParticleSystemRenderSpace;
            static fn get_alignment_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ParticleSystemRenderSpace;
            inst fn get_allowRoll() -> bool;
            static fn get_allowRoll_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_applyActiveColorSpace() -> bool;
            static fn get_applyActiveColorSpace_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_cameraVelocityScale() -> f32;
            static fn get_cameraVelocityScale_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_enableGPUInstancing() -> bool;
            static fn get_enableGPUInstancing_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_flip() -> crate::UnityEngine::Vector3;
            static fn get_flip_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_freeformStretching() -> bool;
            static fn get_freeformStretching_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_lengthScale() -> f32;
            static fn get_lengthScale_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_maskInteraction() -> crate::UnityEngine::SpriteMaskInteraction;
            static fn get_maskInteraction_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::SpriteMaskInteraction;
            inst fn get_maxParticleSize() -> f32;
            static fn get_maxParticleSize_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_meshCount() -> i32;
            static fn get_meshCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_meshDistribution() -> crate::UnityEngine::ParticleSystemMeshDistribution;
            static fn get_meshDistribution_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ParticleSystemMeshDistribution;
            static fn get_mesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_minParticleSize() -> f32;
            static fn get_minParticleSize_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_normalDirection() -> f32;
            static fn get_normalDirection_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_pivot() -> crate::UnityEngine::Vector3;
            static fn get_pivot_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_renderMode() -> crate::UnityEngine::ParticleSystemRenderMode;
            static fn get_renderMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ParticleSystemRenderMode;
            inst fn get_rotateWithStretchDirection() -> bool;
            static fn get_rotateWithStretchDirection_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_shadowBias() -> f32;
            static fn get_shadowBias_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_sortMode() -> crate::UnityEngine::ParticleSystemSortMode;
            static fn get_sortMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ParticleSystemSortMode;
            inst fn get_sortingFudge() -> f32;
            static fn get_sortingFudge_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_trailMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_trailMaterial_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_velocityScale() -> f32;
            static fn get_velocityScale_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_alignment(value: crate::UnityEngine::ParticleSystemRenderSpace);
            static fn set_alignment_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::ParticleSystemRenderSpace);
            inst fn set_allowRoll(value: bool);
            static fn set_allowRoll_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_applyActiveColorSpace(value: bool);
            static fn set_applyActiveColorSpace_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_cameraVelocityScale(value: f32);
            static fn set_cameraVelocityScale_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_enableGPUInstancing(value: bool);
            static fn set_enableGPUInstancing_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_flip(value: crate::UnityEngine::Vector3);
            static fn set_flip_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_freeformStretching(value: bool);
            static fn set_freeformStretching_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_lengthScale(value: f32);
            static fn set_lengthScale_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_maskInteraction(value: crate::UnityEngine::SpriteMaskInteraction);
            static fn set_maskInteraction_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::SpriteMaskInteraction);
            inst fn set_maxParticleSize(value: f32);
            static fn set_maxParticleSize_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn set_meshDistribution(value: crate::UnityEngine::ParticleSystemMeshDistribution);
            static fn set_meshDistribution_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::ParticleSystemMeshDistribution);
            static fn set_mesh_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_minParticleSize(value: f32);
            static fn set_minParticleSize_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_normalDirection(value: f32);
            static fn set_normalDirection_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_oldTrailMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            static fn set_oldTrailMaterial_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_pivot(value: crate::UnityEngine::Vector3);
            static fn set_pivot_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_renderMode(value: crate::UnityEngine::ParticleSystemRenderMode);
            static fn set_renderMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::ParticleSystemRenderMode);
            inst fn set_rotateWithStretchDirection(value: bool);
            static fn set_rotateWithStretchDirection_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_shadowBias(value: f32);
            static fn set_shadowBias_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_sortMode(value: crate::UnityEngine::ParticleSystemSortMode);
            static fn set_sortMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::ParticleSystemSortMode);
            inst fn set_sortingFudge(value: f32);
            static fn set_sortingFudge_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_trailMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            static fn set_trailMaterial_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_velocityScale(value: f32);
            static fn set_velocityScale_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ParticleSystemRenderer+BakeTextureOutput")]
cordl_type! {
    #[il2cpp("UnityEngine", "ParticleSystemRenderer/BakeTextureOutput", feature = "UnityEngine+ParticleSystemRenderer+BakeTextureOutput")]
    struct ParticleSystemRenderer_BakeTextureOutput {
        fields {
            pub vertices: __il::Gc<crate::UnityEngine::Texture2D>,
            pub indices: __il::Gc<crate::UnityEngine::Texture2D>,
        }
    }
}
