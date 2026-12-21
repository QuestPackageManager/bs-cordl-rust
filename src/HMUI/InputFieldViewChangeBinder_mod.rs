use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+InputFieldViewChangeBinder")]
cordl_type! {
    #[il2cpp("HMUI", "InputFieldViewChangeBinder", feature = "HMUI+InputFieldViewChangeBinder")]
    class InputFieldViewChangeBinder: __il::Il2CppObject {
        fields {
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::InputFieldView>, __il::Gc<crate::UnityEngine::Events::UnityAction_1<__il::Gc<crate::HMUI::InputFieldView>>>>>>>,
            pub _enabled: bool,
        }
        methods {
            inst fn AddBinding(inputField: __il::Gc<crate::HMUI::InputFieldView>, action: __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::InputFieldView>>>);
            inst fn AddBindings(bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::HMUI::InputFieldView>, __il::Gc<crate::System::Action_1<__il::Gc<crate::HMUI::InputFieldView>>>>>>>);
            inst fn ClearBindings();
            inst fn Disable();
            inst fn Enable();
            inst fn Init();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
