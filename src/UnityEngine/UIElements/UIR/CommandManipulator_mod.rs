use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandManipulator", feature = "UnityEngine+UIElements+UIR+CommandManipulator")]
    class CommandManipulator: __il::Il2CppObject {
        methods {
            static fn DisableElementRendering(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, renderingDisabled: bool);
            static fn FindHeadCommandInsertionPoint(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, prev: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>, next: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>);
            static fn FindPrevCommand(candidate: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, searchFromHead: bool) -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            static fn FindTailCommandInsertionPoint(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, prev: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>, next: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>);
            static fn InjectCommandInBetween(cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, isHeadCommand: bool, prev: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, next: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn RemoveChain(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>, first: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, last: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn RemoveSingleCommand(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn ReplaceHeadCommands(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, processor: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryProcessor>);
            static fn ReplaceTailCommands(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, processor: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryProcessor>);
            static fn ResetCommands(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
        }
    }
}
