use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RendererUtils+RendererListDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RendererUtils", "RendererListDesc", feature = "UnityEngine+Rendering+RendererUtils+RendererListDesc")]
    struct RendererListDesc {
        fields {
            pub sortingCriteria: crate::UnityEngine::Rendering::SortingCriteria,
            pub rendererConfiguration: crate::UnityEngine::Rendering::PerObjectData,
            pub renderQueueRange: crate::UnityEngine::Rendering::RenderQueueRange,
            pub stateBlock: crate::System::Nullable_1<crate::UnityEngine::Rendering::RenderStateBlock>,
            pub overrideShader: __il::Gc<crate::UnityEngine::Shader>,
            pub overrideMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub excludeObjectMotionVectors: bool,
            pub layerMask: i32,
            pub renderingLayerMask: u32,
            pub _batchLayerMask_k__BackingField: u32,
            pub overrideMaterialPassIndex: i32,
            pub overrideShaderPassIndex: i32,
            pub _cullingResult_k__BackingField: crate::UnityEngine::Rendering::CullingResults,
            pub _camera_k__BackingField: __il::Gc<crate::UnityEngine::Camera>,
            pub _passName_k__BackingField: crate::UnityEngine::Rendering::ShaderTagId,
            pub _passNames_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderTagId>>,
        }
        methods {
            static fn ConvertToParameters(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererUtils::RendererListDesc>) -> crate::UnityEngine::Rendering::RendererListParams;
            inst fn IsValid() -> bool;
            inst fn get_batchLayerMask() -> u32;
            inst fn get_camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_cullingResult() -> crate::UnityEngine::Rendering::CullingResults;
            inst fn get_passName() -> crate::UnityEngine::Rendering::ShaderTagId;
            inst fn get_passNames() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::ShaderTagId>>;
        }
    }
}
