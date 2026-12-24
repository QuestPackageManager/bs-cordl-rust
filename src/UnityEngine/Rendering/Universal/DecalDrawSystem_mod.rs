use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalDrawSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalDrawSystem", feature = "UnityEngine+Rendering+Universal+DecalDrawSystem")]
    class DecalDrawSystem: __il::Il2CppObject, contract = DecalDrawSystem_Methods {
        fields {
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_WorldToDecals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_NormalToDecals: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_DecalLayerMasks: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub _overrideMaterial_k__BackingField: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            inst fn DrawInstanced_ByRef1(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>) = "DrawInstanced";
            inst fn DrawInstanced_RasterCommandBuffer_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>, passIndex: i32) = "DrawInstanced";
            inst fn Draw_ByRef1(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>) = "Draw";
            inst fn Draw_RasterCommandBuffer_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>, passIndex: i32) = "Draw";
            inst fn Execute_ByRef3(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>) = "Execute";
            inst fn Execute_ByRef_DecalEntityChunk_DecalCachedChunk_DecalDrawCallChunk_i32_4(cameraData: __il::ByRef<crate::UnityEngine::Rendering::Universal::CameraData>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>, count: i32) = "Execute";
            inst fn Execute_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "Execute";
            inst fn Execute_RasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>) = "Execute";
            inst fn Execute_RasterCommandBuffer_DecalEntityChunk_DecalCachedChunk_DecalDrawCallChunk_i32_2(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, decalDrawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>, count: i32) = "Execute";
            virtual(4) fn GetMaterial(decalEntityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>) -> __il::Gc<crate::UnityEngine::Material>;
            abstract(5) fn GetPassIndex(decalCachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>) -> i32;
            ctor fn New(sampler: __il::Gc<__il::Il2CppString>, entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(sampler: __il::Gc<__il::Il2CppString>, entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
            inst fn get_overrideMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn set_overrideMaterial(value: __il::Gc<crate::UnityEngine::Material>);
        }
    }
}
