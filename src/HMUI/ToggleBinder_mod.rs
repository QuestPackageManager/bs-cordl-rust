use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ToggleBinder")]
cordl_type! {
    #[il2cpp("HMUI", "ToggleBinder", feature = "HMUI+ToggleBinder")]
    class ToggleBinder: __il::Il2CppObject {
        fields {
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Toggle>, __il::Gc<crate::UnityEngine::Events::UnityAction_1<bool>>>>>>,
            pub _enabled: bool,
        }
        methods {
            inst fn AddBinding_Action_1_0(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>, action: __il::Gc<crate::System::Action_1<bool>>) = "AddBinding";
            inst fn AddBinding__cordl_bool_Action1(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>, enabled: bool, action: __il::Gc<crate::System::Action>) = "AddBinding";
            inst fn AddBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Toggle>, __il::Gc<crate::System::Action_1<bool>>>>>>);
            inst fn ClearBindings();
            inst fn Disable();
            inst fn Enable();
            inst fn Init();
            ctor fn New_0();
            ctor fn New_List_1_1(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Toggle>, __il::Gc<crate::System::Action_1<bool>>>>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_List_1_1(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_2<__il::Gc<crate::UnityEngine::UI::Toggle>, __il::Gc<crate::System::Action_1<bool>>>>>>) = ".ctor";
        }
    }
}
