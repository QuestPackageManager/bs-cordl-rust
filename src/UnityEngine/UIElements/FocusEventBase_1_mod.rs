use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FocusEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FocusEventBase`1", feature = "UnityEngine+UIElements+FocusEventBase_1")]
    class FocusEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, contract = FocusEventBase_1_Methods {
        fields {
            pub _relatedTarget_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Focusable>,
            pub _direction_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>,
            pub _focusController_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::FocusController>,
            pub _IsFocusDelegated_k__BackingField: bool,
        }
        methods {
            static fn GetPooled(target: __il::Gc<crate::UnityEngine::UIElements::IEventHandler>, relatedTarget: __il::Gc<crate::UnityEngine::UIElements::Focusable>, direction: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>, focusController: __il::Gc<crate::UnityEngine::UIElements::FocusController>, bIsFocusDelegated: bool) -> T;
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_IsFocusDelegated() -> bool;
            inst fn get_direction() -> __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>;
            inst fn get_focusController() -> __il::Gc<crate::UnityEngine::UIElements::FocusController>;
            inst fn get_relatedTarget() -> __il::Gc<crate::UnityEngine::UIElements::Focusable>;
            inst fn set_IsFocusDelegated(value: bool);
            inst fn set_direction(value: __il::Gc<crate::UnityEngine::UIElements::FocusChangeDirection>);
            inst fn set_focusController(value: __il::Gc<crate::UnityEngine::UIElements::FocusController>);
            inst fn set_relatedTarget(value: __il::Gc<crate::UnityEngine::UIElements::Focusable>);
        }
    }
}
