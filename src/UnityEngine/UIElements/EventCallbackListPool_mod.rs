use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackListPool")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackListPool", feature = "UnityEngine+UIElements+EventCallbackListPool")]
    class EventCallbackListPool: __il::Il2CppObject {
        fields {
            pub m_Stack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::UIElements::EventCallbackList>>>,
        }
        methods {
            inst fn Get(initializer: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>) -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>;
            ctor fn New();
            inst fn Release(element: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>);
            inst fn _ctor() = ".ctor";
        }
    }
}
