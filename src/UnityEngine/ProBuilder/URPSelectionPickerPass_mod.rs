use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+URPSelectionPickerPass")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "URPSelectionPickerPass", feature = "UnityEngine+ProBuilder+URPSelectionPickerPass")]
    class URPSelectionPickerPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub m_ShaderTagIdList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::ShaderTagId>>,
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+URPSelectionPickerPass+PassData")]
            pub PassData = crate::UnityEngine::ProBuilder::URPSelectionPickerPass_PassData;
        }
        methods {
            static fn ExecutePass(data: __il::Gc<crate::UnityEngine::ProBuilder::URPSelectionPickerPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            inst fn InitRendererLists(frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>, passData: __il::ByRefMut<__il::Gc<crate::UnityEngine::ProBuilder::URPSelectionPickerPass_PassData>>, renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>);
            ctor fn New(layerMask: crate::UnityEngine::LayerMask);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(layerMask: crate::UnityEngine::LayerMask) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+URPSelectionPickerPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "URPSelectionPickerPass/PassData", feature = "UnityEngine+ProBuilder+URPSelectionPickerPass+PassData")]
    class URPSelectionPickerPass_PassData: __il::Il2CppObject {
        fields {
            pub rendererListHandle: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
