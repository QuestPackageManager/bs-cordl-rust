use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RendererListParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RendererListParams", feature = "UnityEngine+Rendering+RendererListParams")]
    struct RendererListParams {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::RendererListParams>,
        }
        fields {
            pub cullingResults: crate::UnityEngine::Rendering::CullingResults,
            pub drawSettings: crate::UnityEngine::Rendering::DrawingSettings,
            pub filteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
            pub tagName: crate::UnityEngine::Rendering::ShaderTagId,
            pub isPassTagName: bool,
            pub tagValues: crate::System::Nullable_1<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ShaderTagId>>,
            pub stateBlocks: crate::System::Nullable_1<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::RenderStateBlock>>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_RendererListParams0(other: crate::UnityEngine::Rendering::RendererListParams) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Validate();
            inst fn _ctor(cullingResults: crate::UnityEngine::Rendering::CullingResults, drawSettings: crate::UnityEngine::Rendering::DrawingSettings, filteringSettings: crate::UnityEngine::Rendering::FilteringSettings) = ".ctor";
            inst fn get_numStateBlocks() -> i32;
            inst fn get_stateBlocksPtr() -> crate::System::IntPtr;
            inst fn get_tagsValuePtr() -> crate::System::IntPtr;
        }
    }
}
