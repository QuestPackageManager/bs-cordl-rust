use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventDispatcherGate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventDispatcherGate", feature = "UnityEngine+UIElements+EventDispatcherGate")]
    struct EventDispatcherGate {
        implements {
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::EventDispatcherGate>,
        }
        fields {
            pub m_Dispatcher: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>,
        }
        methods {
            inst fn Dispose();
            inst fn Equals_EventDispatcherGate0(other: crate::UnityEngine::UIElements::EventDispatcherGate) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(d: __il::Gc<crate::UnityEngine::UIElements::EventDispatcher>) = ".ctor";
        }
    }
}
