use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Manipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Manipulator", feature = "UnityEngine+UIElements+Manipulator")]
    class Manipulator: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::IManipulator,
        }
        fields {
            pub m_Target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        methods {
            ctor fn New();
            virtual(5) fn RegisterCallbacksOnTarget();
            virtual(6) fn UnregisterCallbacksFromTarget();
            inst fn _ctor() = ".ctor";
            inst fn get_target() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn set_target(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
