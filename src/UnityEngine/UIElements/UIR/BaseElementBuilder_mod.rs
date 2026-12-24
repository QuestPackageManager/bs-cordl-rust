use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BaseElementBuilder")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BaseElementBuilder", feature = "UnityEngine+UIElements+UIR+BaseElementBuilder")]
    class BaseElementBuilder: __il::Il2CppObject, contract = BaseElementBuilder_Methods {
        methods {
            inst fn Build(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn BuildRenderTreeQuadElement(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn BuildStandardElement(mgc: __il::Gc<__il::Il2CppObject>);
            abstract(5) fn DrawVisualElementBackground(mgc: __il::Gc<__il::Il2CppObject>);
            abstract(6) fn DrawVisualElementBorder(mgc: __il::Gc<__il::Il2CppObject>);
            abstract(7) fn DrawVisualElementStencilMask(mgc: __il::Gc<__il::Il2CppObject>);
            static fn InvokeGenerateVisualContent(mgc: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            static fn PopVisualElementClipping(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn PushVisualElementClipping(mgc: __il::Gc<__il::Il2CppObject>);
            abstract(4) fn RequiresStencilMask(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            abstract(8) fn ScheduleMeshGenerationJobs(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
