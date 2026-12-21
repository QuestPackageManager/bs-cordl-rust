use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TouchScreenKeyboard")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchScreenKeyboard", feature = "UnityEngine+TouchScreenKeyboard")]
    class TouchScreenKeyboard: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        types {
            #[cfg(feature = "UnityEngine+TouchScreenKeyboard+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::TouchScreenKeyboard_BindingsMarshaller;
            #[cfg(feature = "UnityEngine+TouchScreenKeyboard+InputFieldAppearance")]
            pub InputFieldAppearance = crate::UnityEngine::TouchScreenKeyboard_InputFieldAppearance;
            #[cfg(feature = "UnityEngine+TouchScreenKeyboard+Status")]
            pub Status = crate::UnityEngine::TouchScreenKeyboard_Status;
        }
        methods {
            inst fn Destroy();
            virtual(1) fn Finalize();
            static fn GetSelection(start: __il::ByRefMut<i32>, length: __il::ByRefMut<i32>);
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            static fn IsInPlaceEditingAllowed() -> bool;
            ctor fn New(text: __il::Gc<__il::Il2CppString>, keyboardType: crate::UnityEngine::TouchScreenKeyboardType, autocorrection: bool, multiline: bool, secure: bool, alert: bool, textPlaceholder: __il::Gc<__il::Il2CppString>, characterLimit: i32);
            static fn Open_Il2CppString_TouchScreenKeyboardType2(text: __il::Gc<__il::Il2CppString>, keyboardType: crate::UnityEngine::TouchScreenKeyboardType) -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard> = "Open";
            static fn Open__cordl_bool__cordl_bool__cordl_bool1(text: __il::Gc<__il::Il2CppString>, keyboardType: crate::UnityEngine::TouchScreenKeyboardType, autocorrection: bool, multiline: bool, secure: bool) -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard> = "Open";
            static fn Open__cordl_bool__cordl_bool__cordl_bool__cordl_bool_Il2CppString_i32_0(text: __il::Gc<__il::Il2CppString>, keyboardType: crate::UnityEngine::TouchScreenKeyboardType, autocorrection: bool, multiline: bool, secure: bool, alert: bool, textPlaceholder: __il::Gc<__il::Il2CppString>, characterLimit: i32) -> __il::Gc<crate::UnityEngine::TouchScreenKeyboard> = "Open";
            static fn SetSelection(start: i32, length: i32);
            static fn TouchScreenKeyboard_InternalConstructorHelper(arguments: __il::ByRefMut<crate::UnityEngine::TouchScreenKeyboard_InternalConstructorHelperArguments>, text: __il::Gc<__il::Il2CppString>, textPlaceholder: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn TouchScreenKeyboard_InternalConstructorHelper_Injected(arguments: __il::ByRefMut<crate::UnityEngine::TouchScreenKeyboard_InternalConstructorHelperArguments>, text: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, textPlaceholder: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            inst fn _ctor(text: __il::Gc<__il::Il2CppString>, keyboardType: crate::UnityEngine::TouchScreenKeyboardType, autocorrection: bool, multiline: bool, secure: bool, alert: bool, textPlaceholder: __il::Gc<__il::Il2CppString>, characterLimit: i32) = ".ctor";
            inst fn get_active() -> bool;
            static fn get_active_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canGetSelection() -> bool;
            static fn get_canGetSelection_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_canSetSelection() -> bool;
            static fn get_canSetSelection_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn get_disableInPlaceEditing() -> bool;
            static fn get_inputFieldAppearance() -> crate::UnityEngine::TouchScreenKeyboard_InputFieldAppearance;
            static fn get_isInPlaceEditingAllowed() -> bool;
            static fn get_isSupported() -> bool;
            inst fn get_selection() -> crate::UnityEngine::RangeInt;
            inst fn get_status() -> crate::UnityEngine::TouchScreenKeyboard_Status;
            static fn get_status_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TouchScreenKeyboard_Status;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            static fn get_text_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_active(value: bool);
            static fn set_active_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_characterLimit(value: i32);
            static fn set_characterLimit_Injected(_unity_self: crate::System::IntPtr, value: i32);
            static fn set_hideInput(value: bool);
            inst fn set_selection(value: crate::UnityEngine::RangeInt);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            static fn set_text_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TouchScreenKeyboard+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchScreenKeyboard/BindingsMarshaller", feature = "UnityEngine+TouchScreenKeyboard+BindingsMarshaller")]
    class TouchScreenKeyboard_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(touchScreenKeyboard: __il::Gc<crate::UnityEngine::TouchScreenKeyboard>) -> crate::System::IntPtr;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TouchScreenKeyboard+InputFieldAppearance")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchScreenKeyboard/InputFieldAppearance")]
    enum TouchScreenKeyboard_InputFieldAppearance: i32 {
        AlwaysHidden = 2i32,
        AlwaysVisible = 1i32,
        Customizable = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TouchScreenKeyboard+Status")]
cordl_type! {
    #[il2cpp("UnityEngine", "TouchScreenKeyboard/Status")]
    enum TouchScreenKeyboard_Status: i32 {
        Canceled = 2i32,
        Done = 1i32,
        LostFocus = 3i32,
        Visible = 0i32,
    }
}
