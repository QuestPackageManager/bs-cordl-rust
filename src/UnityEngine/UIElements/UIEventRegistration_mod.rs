use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIEventRegistration")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UIEventRegistration", feature = "UnityEngine+UIElements+UIEventRegistration")]
    class UIEventRegistration: __il::Il2CppObject {
        methods {
            static fn CleanupRoots();
            static fn EndContainerGUIFromException(exception: __il::Gc<crate::System::Exception>) -> bool;
            static fn MakeCurrentIMGUIContainerDirty();
            static fn ProcessEvent(instanceID: i32, nativeEventPtr: crate::System::IntPtr) -> bool;
            static fn RegisterUIElementSystem(utility: __il::Gc<crate::UnityEngine::UIElements::IUIElementsUtility>);
            static fn ReleaseCapture();
            static fn TakeCapture();
        }
    }
}
