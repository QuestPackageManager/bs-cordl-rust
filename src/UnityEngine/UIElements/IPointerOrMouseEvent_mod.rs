use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPointerOrMouseEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPointerOrMouseEvent", feature = "UnityEngine+UIElements+IPointerOrMouseEvent")]
    interface IPointerOrMouseEvent {
        methods {
            virtual(0) fn get_pointerId() -> i32;
            virtual(1) fn get_position() -> crate::UnityEngine::Vector3;
        }
    }
}
