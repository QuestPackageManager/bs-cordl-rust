use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelStructAdapter")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelStructAdapter", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructAdapter")]
    class AccelStructAdapter: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>,
            pub _instances: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances>,
            pub _objectHandleToInstances: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructAdapter_InstanceIDs>>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructAdapter+InstanceIDs")]
            pub InstanceIDs = crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructAdapter_InstanceIDs;
        }
        methods {
            inst fn AddHeightmap(terrainDesc: crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainDesc, instanceHandles: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructAdapter_InstanceIDs>>>);
            inst fn AddInstance_MeshInstanceDesc_u32_u32_3(instanceDesc: crate::UnityEngine::Rendering::UnifiedRayTracing::MeshInstanceDesc, materialID: u32, renderingLayerMask: u32) -> crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructAdapter_InstanceIDs = "AddInstance";
            inst fn AddInstance_i32_Component_Span_1_Span_1_Span_1_u32_0(objectHandle: i32, meshRendererOrTerrain: __il::Gc<crate::UnityEngine::Component>, perSubMeshMask: crate::System::Span_1<u32>, perSubMeshMaterialIDs: crate::System::Span_1<u32>, perSubMeshIsOpaque: crate::System::Span_1<bool>, renderingLayerMask: u32) = "AddInstance";
            inst fn AddInstance_i32_Mesh_Matrix4x4_Span_1_Span_1_Span_1_u32_1(objectHandle: i32, mesh: __il::Gc<crate::UnityEngine::Mesh>, localToWorldMatrix: crate::UnityEngine::Matrix4x4, perSubMeshMask: crate::System::Span_1<u32>, perSubMeshMaterialIDs: crate::System::Span_1<u32>, perSubMeshIsOpaque: crate::System::Span_1<bool>, renderingLayerMask: u32) = "AddInstance";
            inst fn AddInstance_i32_TerrainDesc2(objectHandle: i32, terrainDesc: crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainDesc) = "AddInstance";
            inst fn AddTrees(terrainDesc: crate::UnityEngine::Rendering::UnifiedRayTracing::TerrainDesc, instanceHandles: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructAdapter_InstanceIDs>>>);
            inst fn Bind(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, propertyName: __il::Gc<__il::Il2CppString>, shader: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader>);
            inst fn Build(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>);
            inst fn Dispose();
            inst fn GetAccelerationStructure() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>;
            inst fn GetInstanceIDs(rendererID: i32, instanceIDs: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i32>>>) -> bool;
            ctor fn New_GeometryPool0(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, geometryPool: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>);
            ctor fn New_RayTracingResources1(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>);
            inst fn NextFrame();
            inst fn RemoveInstance(objectHandle: i32);
            inst fn UpdateInstanceMask_Span_1_0(objectHandle: i32, perSubMeshMask: crate::System::Span_1<u32>) = "UpdateInstanceMask";
            inst fn UpdateInstanceMask_u32_1(objectHandle: i32, mask: u32) = "UpdateInstanceMask";
            inst fn UpdateInstanceMaterialIDs(objectHandle: i32, perSubMeshMaterialIDs: crate::System::Span_1<u32>);
            inst fn UpdateInstanceTransform(objectHandle: i32, localToWorldMatrix: crate::UnityEngine::Matrix4x4);
            inst fn _ctor_GeometryPool0(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, geometryPool: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>) = ".ctor";
            inst fn _ctor_RayTracingResources1(accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>, resources: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::RayTracingResources>) = ".ctor";
            inst fn get_GeometryPool() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::GeometryPool>;
            inst fn get_Instances() -> __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::AccelStructInstances>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+AccelStructAdapter+InstanceIDs"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "AccelStructAdapter/InstanceIDs", feature = "UnityEngine+Rendering+UnifiedRayTracing+AccelStructAdapter+InstanceIDs")]
    struct AccelStructAdapter_InstanceIDs {
        fields {
            pub InstanceID: i32,
            pub AccelStructID: i32,
        }
    }
}
