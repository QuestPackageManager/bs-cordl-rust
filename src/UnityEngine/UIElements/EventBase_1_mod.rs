use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+EventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "EventBase`1", feature = "UnityEngine+UIElements+EventBase_1")]
    class EventBase_1<T>: crate::UnityEngine::UIElements::EventBase, contract = EventBase_1_Methods {
        fields {
            pub m_RefCount: i32,
        }
        methods {
            virtual(14) fn Acquire();
            inst fn Dispose();
            static fn GetPooled_0() -> T = "GetPooled";
            static fn GetPooled_EventBase1(e: __il::Gc<crate::UnityEngine::UIElements::EventBase>) -> T = "GetPooled";
            virtual(13) fn Init();
            ctor fn New();
            static fn ReleasePooled(evt: T);
            static fn SetCreateFunction(createMethod: __il::Gc<crate::System::Func_1<T>>);
            static fn TypeId() -> i64;
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_eventTypeId() -> i64;
        }
    }
}
