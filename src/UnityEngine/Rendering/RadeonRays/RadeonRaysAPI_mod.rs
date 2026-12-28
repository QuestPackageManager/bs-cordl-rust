use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RadeonRaysAPI", feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysAPI")]
    class RadeonRaysAPI: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub buildBvh: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::HlbvhBuilder>,
            pub buildTopLevelBvh: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::HlbvhTopLevelBuilder>,
            pub restructureBvh: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RestructureBvh>,
        }
        consts {
            BufferTarget: crate::UnityEngine::GraphicsBuffer_Target = <crate::UnityEngine::GraphicsBuffer_Target>::Structured;
        }
        methods {
            inst fn BuildMeshAccelStruct(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, buildInfo: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo, buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, result: __il::ByRef<crate::UnityEngine::Rendering::RadeonRays::BottomLevelLevelAccelStruct>);
            inst fn BuildSceneAccelStruct(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, meshAccelStructsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, instances: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::Instance>>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) -> crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct;
            static fn BvhInternalNodeSizeInBytes() -> i32;
            static fn BvhInternalNodeSizeInDwords() -> i32;
            static fn BvhLeafNodeSizeInBytes() -> i32;
            static fn BvhLeafNodeSizeInDwords() -> i32;
            inst fn CreateSceneAccelStructBuffers(meshAccelStructsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, tlasSizeInDwords: u32, instances: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::Instance>>) -> crate::UnityEngine::Rendering::RadeonRays::TopLevelAccelStruct;
            inst fn Dispose();
            inst fn GetMeshBuildMemoryRequirements(buildInfo: crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo, buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags) -> crate::UnityEngine::Rendering::RadeonRays::MeshBuildMemoryRequirements;
            inst fn GetSceneBuildMemoryRequirements(instanceCount: u32) -> crate::UnityEngine::Rendering::RadeonRays::SceneBuildMemoryRequirements;
            inst fn GetSceneMemoryRequirements(buildInfos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RadeonRays::MeshBuildInfo>>, buildFlags: crate::UnityEngine::Rendering::RadeonRays::BuildFlags) -> __il::Gc<crate::UnityEngine::Rendering::RadeonRays::SceneMemoryRequirements>;
            static fn GetTraceMemoryRequirements(rayCount: u32) -> u64;
            ctor fn New(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>);
            inst fn _ctor(shaders: __il::Gc<crate::UnityEngine::Rendering::RadeonRays::RadeonRaysShaders>) = ".ctor";
        }
    }
}
