use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Cursor")]
cordl_type! {
    #[il2cpp("UnityEngine", "Cursor", feature = "UnityEngine+Cursor")]
    class Cursor: __il::Il2CppObject {
        methods {
            static fn SetCursor(texture: __il::Gc<crate::UnityEngine::Texture2D>, hotspot: crate::UnityEngine::Vector2, cursorMode: crate::UnityEngine::CursorMode);
            static fn SetCursor_Injected(texture: crate::System::IntPtr, hotspot: __il::ByRef<crate::UnityEngine::Vector2>, cursorMode: crate::UnityEngine::CursorMode);
            static fn get_lockState() -> crate::UnityEngine::CursorLockMode;
            static fn set_lockState(value: crate::UnityEngine::CursorLockMode);
            static fn set_visible(value: bool);
        }
    }
}
