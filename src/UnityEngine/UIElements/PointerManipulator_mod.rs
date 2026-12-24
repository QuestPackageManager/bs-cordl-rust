use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PointerManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PointerManipulator", feature = "UnityEngine+UIElements+PointerManipulator")]
    class PointerManipulator: crate::UnityEngine::UIElements::MouseManipulator, contract = PointerManipulator_Methods {
        fields {
            pub m_CurrentPointerId: i32,
        }
        methods {
            inst fn CanStartManipulation(e: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            inst fn CanStopManipulation(e: __il::Gc<crate::UnityEngine::UIElements::IPointerEvent>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
