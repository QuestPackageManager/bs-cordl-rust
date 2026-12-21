use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Input")]
cordl_type! {
    #[il2cpp("UnityEngine", "Input", feature = "UnityEngine+Input")]
    class Input: __il::Il2CppObject {
        methods {
            static fn CheckDisabled() -> bool;
            static fn ClearLastPenContactEvent();
            static fn GetAxis(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            static fn GetAxisRaw(axisName: __il::Gc<__il::Il2CppString>) -> f32;
            static fn GetButton(buttonName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetButtonDown(buttonName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn GetKey(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetKeyDown(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetKeyDownInt(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetKeyInt(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetKeyUp(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetKeyUpInt(key: crate::UnityEngine::KeyCode) -> bool;
            static fn GetLastPenContactEvent() -> crate::UnityEngine::PenData;
            static fn GetLastPenContactEvent_Injected(ret: __il::ByRefMut<crate::UnityEngine::PenData>);
            static fn GetMouseButton(button: i32) -> bool;
            static fn GetMouseButtonDown(button: i32) -> bool;
            static fn GetMouseButtonUp(button: i32) -> bool;
            static fn GetMousePresentInternal() -> bool;
            static fn GetTouch(index: i32) -> crate::UnityEngine::Touch;
            static fn GetTouchSupportedInternal() -> bool;
            static fn GetTouch_Injected(index: i32, ret: __il::ByRefMut<crate::UnityEngine::Touch>);
            static fn get_anyKey() -> bool;
            static fn get_compositionCursorPos() -> crate::UnityEngine::Vector2;
            static fn get_compositionCursorPos_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_compositionString() -> __il::Gc<__il::Il2CppString>;
            static fn get_compositionString_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_imeCompositionMode() -> crate::UnityEngine::IMECompositionMode;
            static fn get_inputString() -> __il::Gc<__il::Il2CppString>;
            static fn get_inputString_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_mousePosition() -> crate::UnityEngine::Vector3;
            static fn get_mousePosition_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn get_mousePresent() -> bool;
            static fn get_mouseScrollDelta() -> crate::UnityEngine::Vector2;
            static fn get_mouseScrollDelta_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn get_simulateTouchEnabled() -> bool;
            static fn get_touchCount() -> i32;
            static fn get_touchSupported() -> bool;
            static fn set_compositionCursorPos(value: crate::UnityEngine::Vector2);
            static fn set_compositionCursorPos_Injected(value: __il::ByRef<crate::UnityEngine::Vector2>);
            static fn set_imeCompositionMode(value: crate::UnityEngine::IMECompositionMode);
        }
    }
}
