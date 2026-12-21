use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+MouseBinder")]
cordl_type! {
    #[il2cpp("HMUI", "MouseBinder", feature = "HMUI+MouseBinder")]
    class MouseBinder: __il::Il2CppObject {
        fields {
            pub _enabled_k__BackingField: bool,
            pub _scrollBindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::UnityAction_1<f32>>>>,
            pub _buttonBindings: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_3<crate::HMUI::MouseBinder_ButtonType, crate::HMUI::MouseBinder_MouseEventType, __il::Gc<crate::UnityEngine::Events::UnityAction>>>>,
        }
        types {
            #[cfg(feature = "HMUI+MouseBinder+ButtonType")]
            pub ButtonType = crate::HMUI::MouseBinder_ButtonType;
            #[cfg(feature = "HMUI+MouseBinder+MouseEventType")]
            pub MouseEventType = crate::HMUI::MouseBinder_MouseEventType;
        }
        methods {
            inst fn AddButtonBinding(buttonType: crate::HMUI::MouseBinder_ButtonType, keyBindingType: crate::HMUI::MouseBinder_MouseEventType, action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn AddButtonBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Tuple_3<crate::HMUI::MouseBinder_ButtonType, crate::HMUI::MouseBinder_MouseEventType, __il::Gc<crate::UnityEngine::Events::UnityAction>>>>>);
            inst fn AddScrollBinding(action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<f32>>);
            inst fn AddScrollBindings(bindingData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::UnityAction_1<f32>>>>);
            inst fn ClearBindings();
            inst fn Init();
            inst fn ManualUpdate();
            ctor fn New();
            inst fn RemoveButtonBinding(buttonType: crate::HMUI::MouseBinder_ButtonType, keyBindingType: crate::HMUI::MouseBinder_MouseEventType, action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn RemoveScrollBinding(action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<f32>>);
            inst fn _ctor() = ".ctor";
            inst fn get_enabled() -> bool;
            inst fn set_enabled(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+MouseBinder+ButtonType")]
cordl_type! {
    #[il2cpp("HMUI", "MouseBinder/ButtonType")]
    enum MouseBinder_ButtonType: i32 {
        Middle = 2i32,
        Primary = 0i32,
        Secondary = 1i32,
    }
}
#[cfg(feature = "cordl_class_HMUI+MouseBinder+MouseEventType")]
cordl_type! {
    #[il2cpp("HMUI", "MouseBinder/MouseEventType")]
    enum MouseBinder_MouseEventType: i32 {
        ButtonDown = 0i32,
        ButtonPress = 2i32,
        ButtonUp = 1i32,
    }
}
