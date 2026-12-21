use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIUtility", feature = "UnityEngine+GUIUtility")]
    class GUIUtility: __il::Il2CppObject {
        methods {
            static fn AlignRectToDevice_ByRefMut_ByRefMut0(rect: crate::UnityEngine::Rect, widthInPixels: __il::ByRefMut<i32>, heightInPixels: __il::ByRefMut<i32>) -> crate::UnityEngine::Rect = "AlignRectToDevice";
            static fn AlignRectToDevice_Injected(rect: __il::ByRef<crate::UnityEngine::Rect>, widthInPixels: __il::ByRefMut<i32>, heightInPixels: __il::ByRefMut<i32>, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn AlignRectToDevice_Rect1(rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Rect = "AlignRectToDevice";
            static fn BeginContainer(objectGUIState: __il::Gc<crate::UnityEngine::ObjectGUIState>);
            static fn BeginContainerFromOwner(owner: __il::Gc<crate::UnityEngine::ScriptableObject>);
            static fn BeginContainerFromOwner_Injected(owner: crate::System::IntPtr);
            static fn BeginContainer_Injected(objectGUIState: crate::System::IntPtr);
            static fn BeginGUI(skinMode: i32, instanceID: i32, useGUILayout: i32);
            static fn CheckForTabEvent(evt: __il::Gc<crate::UnityEngine::Event>) -> i32;
            static fn CheckForTabEvent_Injected(evt: crate::System::IntPtr) -> i32;
            static fn CheckOnGUI();
            static fn DestroyGUI(instanceID: i32);
            static fn EndContainer();
            static fn EndContainerGUIFromException(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn EndGUI(layoutType: i32);
            static fn EndGUIFromException(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn ExitGUI();
            static fn GetControlID_Rect0(hint: i32, focusType: crate::UnityEngine::FocusType, rect: crate::UnityEngine::Rect) -> i32 = "GetControlID";
            static fn GetControlID_i32_FocusType1(hint: i32, focus: crate::UnityEngine::FocusType) -> i32 = "GetControlID";
            static fn GetDefaultSkin() -> __il::Gc<crate::UnityEngine::GUISkin>;
            static fn HasFocusableControls() -> bool;
            static fn HasKeyFocus(controlID: i32) -> bool;
            static fn HitTest__cordl_bool1(rect: crate::UnityEngine::Rect, point: crate::UnityEngine::Vector2, isDirectManipulationDevice: bool) -> bool = "HitTest";
            static fn HitTest_i32_0(rect: crate::UnityEngine::Rect, point: crate::UnityEngine::Vector2, offset: i32) -> bool = "HitTest";
            static fn Internal_EndContainer();
            static fn Internal_ExitGUI();
            static fn Internal_GetControlID(hint: i32, focusType: crate::UnityEngine::FocusType, rect: crate::UnityEngine::Rect) -> i32;
            static fn Internal_GetControlID_Injected(hint: i32, focusType: crate::UnityEngine::FocusType, rect: __il::ByRef<crate::UnityEngine::Rect>) -> i32;
            static fn Internal_GetDefaultSkin(skinMode: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Internal_GetHotControl() -> i32;
            static fn Internal_GetKeyboardControl() -> i32;
            static fn Internal_SetHotControl(value: i32);
            static fn Internal_SetKeyboardControl(value: i32);
            static fn IsExitGUIException(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn MarkGUIChanged();
            static fn OwnsId(id: i32) -> bool;
            static fn ProcessEvent(instanceID: i32, nativeEventPtr: crate::System::IntPtr, result: __il::ByRefMut<bool>);
            static fn RemoveCapture();
            static fn ResetGlobalState();
            static fn SetKeyboardControlToFirstControlId();
            static fn SetKeyboardControlToLastControlId();
            static fn ShouldRethrowException(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn TakeCapture();
            static fn WarnOnGUI();
            static fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            static fn get_compositionString_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_guiDepth() -> i32;
            static fn get_hotControl() -> i32;
            static fn get_isUITK() -> bool;
            static fn get_keyboardControl() -> i32;
            static fn get_pixelsPerPoint() -> f32;
            static fn get_systemCopyBuffer() -> __il::Gc<__il::Il2CppString>;
            static fn get_systemCopyBuffer_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_textFieldInput() -> bool;
            static fn set_compositionCursorPos(value: crate::UnityEngine::Vector2);
            static fn set_compositionCursorPos_Injected(value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_guiIsExiting(value: bool);
            static fn set_hotControl(value: i32);
            static fn set_imeCompositionMode(value: crate::UnityEngine::IMECompositionMode);
            static fn set_isUITK(value: bool);
            static fn set_keyboardControl(value: i32);
            static fn set_mouseUsed(value: bool);
            static fn set_pixelsPerPoint(value: f32);
            static fn set_systemCopyBuffer(value: __il::Gc<__il::Il2CppString>);
            static fn set_systemCopyBuffer_Injected(value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
        }
    }
}
