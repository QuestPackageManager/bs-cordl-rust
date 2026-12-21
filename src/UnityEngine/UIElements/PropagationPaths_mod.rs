use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PropagationPaths")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PropagationPaths", feature = "UnityEngine+UIElements+PropagationPaths")]
    class PropagationPaths: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub trickleDownPath: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub bubbleUpPath: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
        }
        methods {
            static fn Build(elem: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>, eventCategories: i32) -> __il::Gc<crate::UnityEngine::UIElements::PropagationPaths>;
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
