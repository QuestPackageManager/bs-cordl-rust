use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IManipulator", feature = "UnityEngine+UIElements+IManipulator")]
    interface IManipulator, contract = IManipulator_Methods {
        methods {
            virtual(0) fn set_target(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
