use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerOrMouseEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPointerOrMouseEvent", feature = "UnityEngine+UIElements+IPointerOrMouseEvent")]
    interface IPointerOrMouseEvent, contract = IPointerOrMouseEvent_Methods {
        methods {
            virtual(2) fn get_panelRay() -> crate::System::Nullable_1<crate::UnityEngine::Ray>;
            virtual(0) fn get_position() -> crate::UnityEngine::Vector3;
            virtual(1) fn set_deltaPosition(value: crate::UnityEngine::Vector3);
        }
    }
}
