use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventCallbackList")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventCallbackList", feature = "UnityEngine+UIElements+EventCallbackList")]
    class EventCallbackList: __il::Il2CppObject {
        fields {
            pub m_Array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>>>,
            pub m_Count: i32,
        }
        methods {
            inst fn Add(item: __il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>);
            inst fn AddRange(list: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>);
            inst fn Clear();
            inst fn Find(eventTypeId: i64, callback: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>;
            ctor fn New_0();
            ctor fn New_EventCallbackList1(source: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>);
            inst fn Remove(eventTypeId: i64, callback: __il::Gc<crate::System::Delegate>, removedFunctor: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_EventCallbackList1(source: __il::Gc<crate::UnityEngine::UIElements::EventCallbackList>) = ".ctor";
            inst fn get_Span() -> crate::System::Span_1<__il::Gc<crate::UnityEngine::UIElements::EventCallbackFunctorBase>>;
        }
    }
}
