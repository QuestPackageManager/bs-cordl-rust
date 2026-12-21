use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+KeyboardBinder")]
cordl_type! {
    #[il2cpp("HMUI", "KeyboardBinder", feature = "HMUI+KeyboardBinder")]
    class KeyboardBinder: __il::Il2CppObject {
        fields {
            pub _enabled_k__BackingField: bool,
            pub _shouldClearBindings: bool,
            pub _newBindings: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::KeyCode, crate::HMUI::KeyboardBinder_KeyBindingType, __il::Gc<crate::UnityEngine::Events::UnityAction_1<bool>>>>>,
            pub _bindings: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::UnityEngine::KeyCode, crate::HMUI::KeyboardBinder_KeyBindingType, __il::Gc<crate::UnityEngine::Events::UnityAction_1<bool>>>>>,
        }
        types {
            #[cfg(feature = "HMUI+KeyboardBinder+KeyBindingType")]
            pub KeyBindingType = crate::HMUI::KeyboardBinder_KeyBindingType;
        }
        methods {
            inst fn AddBinding(keyCode: crate::UnityEngine::KeyCode, keyBindingType: crate::HMUI::KeyboardBinder_KeyBindingType, action: __il::Gc<crate::System::Action_1<bool>>);
            inst fn AddBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_3<crate::UnityEngine::KeyCode, crate::HMUI::KeyboardBinder_KeyBindingType, __il::Gc<crate::System::Action_1<bool>>>>>>);
            inst fn ClearBindings();
            inst fn Init();
            inst fn ManualUpdate();
            ctor fn New_0();
            ctor fn New_KeyCode_KeyboardBinder_KeyBindingType_Action_1_1(keycode: crate::UnityEngine::KeyCode, keyBindingType: crate::HMUI::KeyboardBinder_KeyBindingType, action: __il::Gc<crate::System::Action_1<bool>>);
            ctor fn New_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_3<crate::UnityEngine::KeyCode, crate::HMUI::KeyboardBinder_KeyBindingType, __il::Gc<crate::System::Action_1<bool>>>>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_KeyCode_KeyboardBinder_KeyBindingType_Action_1_1(keycode: crate::UnityEngine::KeyCode, keyBindingType: crate::HMUI::KeyboardBinder_KeyBindingType, action: __il::Gc<crate::System::Action_1<bool>>) = ".ctor";
            inst fn _ctor_List_1_2(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_3<crate::UnityEngine::KeyCode, crate::HMUI::KeyboardBinder_KeyBindingType, __il::Gc<crate::System::Action_1<bool>>>>>>) = ".ctor";
            inst fn get_enabled() -> bool;
            inst fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+KeyboardBinder+KeyBindingType")]
cordl_type! {
    #[il2cpp("HMUI", "KeyboardBinder/KeyBindingType")]
    enum KeyboardBinder_KeyBindingType: i32 {
        KeyDown = 0i32,
        KeyPress = 2i32,
        KeyUp = 1i32,
    }
}
