use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+DefaultElementBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "DefaultElementBuilder", feature = "UnityEngine+UIElements+UIR+DefaultElementBuilder")]
    class DefaultElementBuilder: crate::UnityEngine::UIElements::UIR::BaseElementBuilder {
        fields {
            pub m_RenderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>,
        }
        methods {
            virtual(5) fn DrawVisualElementBackground(mgc: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn DrawVisualElementBorder(mgc: __il::Gc<__il::Il2CppObject>);
            virtual(7) fn DrawVisualElementStencilMask(mgc: __il::Gc<__il::Il2CppObject>);
            static fn GenerateStencilClipEntryForRoundedRectBackground(mgc: __il::Gc<__il::Il2CppObject>);
            ctor fn New(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>);
            virtual(4) fn RequiresStencilMask(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            virtual(8) fn ScheduleMeshGenerationJobs(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>) = ".ctor";
        }
    }
}
