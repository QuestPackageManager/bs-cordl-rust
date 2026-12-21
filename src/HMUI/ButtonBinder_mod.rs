use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ButtonBinder")]
cordl_type! {
    #[il2cpp("HMUI", "ButtonBinder", feature = "HMUI+ButtonBinder")]
    class ButtonBinder: __il::Il2CppObject {
        fields {
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Button>, __il::Gc<crate::UnityEngine::Events::UnityAction>>>>>,
        }
        methods {
            inst fn AddBinding(button: __il::Gc<crate::UnityEngine::UI::Button>, action: __il::Gc<crate::System::Action>);
            inst fn AddBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Button>, __il::Gc<crate::System::Action>>>>>);
            inst fn ClearBindings();
            inst fn Init();
            ctor fn New_0();
            ctor fn New_Button_Action1(button: __il::Gc<crate::UnityEngine::UI::Button>, action: __il::Gc<crate::System::Action>);
            ctor fn New_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Button>, __il::Gc<crate::System::Action>>>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Button_Action1(button: __il::Gc<crate::UnityEngine::UI::Button>, action: __il::Gc<crate::System::Action>) = ".ctor";
            inst fn _ctor_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Button>, __il::Gc<crate::System::Action>>>>>) = ".ctor";
        }
    }
}
