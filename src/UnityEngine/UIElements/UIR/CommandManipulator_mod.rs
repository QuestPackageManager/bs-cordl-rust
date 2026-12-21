use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandManipulator", feature = "UnityEngine+UIElements+UIR+CommandManipulator")]
    class CommandManipulator: __il::Il2CppObject {
        methods {
            static fn DisableElementRendering(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, renderingDisabled: bool);
            static fn FindHeadCommandInsertionPoint(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prev: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>, next: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>);
            static fn FindTailCommandInsertionPoint(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, prev: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>, next: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>);
            static fn InjectCommandInBetween(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, prev: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, next: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn IsParentOrAncestorOf(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, child: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn RemoveChain(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, first: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, last: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn RemoveSingleCommand(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            static fn ReplaceCommands(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, processor: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryProcessor>);
            static fn ResetCommands(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
