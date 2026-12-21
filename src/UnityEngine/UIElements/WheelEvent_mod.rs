use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+WheelEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "WheelEvent", feature = "UnityEngine+UIElements+WheelEvent")]
    class WheelEvent: crate::UnityEngine::UIElements::MouseEventBase_1<__il::Gc<crate::UnityEngine::UIElements::WheelEvent>> {
        fields {
            pub _delta_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled_Event0(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> __il::Gc<crate::UnityEngine::UIElements::WheelEvent> = "GetPooled";
            static fn GetPooled_Vector3_IPointerEvent2(delta: crate::UnityEngine::Vector3, pointerEvent: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> __il::Gc<crate::UnityEngine::UIElements::WheelEvent> = "GetPooled";
            static fn GetPooled_Vector3_Vector3_EventModifiers1(delta: crate::UnityEngine::Vector3, mousePosition: crate::UnityEngine::Vector3, modifiers: crate::UnityEngine::EventModifiers) -> __il::Gc<crate::UnityEngine::UIElements::WheelEvent> = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_delta() -> crate::UnityEngine::Vector3;
            inst fn set_delta(value: crate::UnityEngine::Vector3);
        }
    }
}
