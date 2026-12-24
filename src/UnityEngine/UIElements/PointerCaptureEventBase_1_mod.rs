use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerCaptureEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerCaptureEventBase`1", feature = "UnityEngine+UIElements+PointerCaptureEventBase_1")]
    class PointerCaptureEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, contract = PointerCaptureEventBase_1_Methods {
        fields {
            pub _relatedTarget_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>,
            pub _pointerId_k__BackingField: i32,
        }
        methods {
            static fn GetPooled(target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, relatedTarget: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, pointerId: i32) -> T;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_pointerId() -> i32;
            inst fn set_pointerId(value: i32);
            inst fn set_relatedTarget(value: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>);
        }
    }
}
