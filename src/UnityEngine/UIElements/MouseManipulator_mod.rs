use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MouseManipulator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MouseManipulator", feature = "UnityEngine+UIElements+MouseManipulator")]
    class MouseManipulator: crate::UnityEngine::UIElements::Manipulator, contract = MouseManipulator_Methods {
        fields {
            pub _activators_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::ManipulatorActivationFilter>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_activators() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::ManipulatorActivationFilter>>;
            inst fn set_activators(value: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::ManipulatorActivationFilter>>);
        }
    }
}
