use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IUIElementsUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IUIElementsUtility", feature = "UnityEngine+UIElements+IUIElementsUtility")]
    interface IUIElementsUtility, contract = IUIElementsUtility_Methods {
        methods {
            virtual(3) fn CleanupRoots() -> bool;
            virtual(4) fn EndContainerGUIFromException(exception: __il::Gc<crate::System::Exception>) -> bool;
            virtual(5) fn MakeCurrentIMGUIContainerDirty() -> bool;
            virtual(2) fn ProcessEvent(instanceID: i32, nativeEventPtr: crate::System::IntPtr, eventHandled: __il::ByRefMut<bool>) -> bool;
            virtual(1) fn ReleaseCapture() -> bool;
            virtual(0) fn TakeCapture() -> bool;
        }
    }
}
