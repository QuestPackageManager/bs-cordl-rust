use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ICursorManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ICursorManager", feature = "UnityEngine+UIElements+ICursorManager")]
    interface ICursorManager, contract = ICursorManager_Methods {
        methods {
            virtual(1) fn ResetCursor();
            virtual(0) fn SetCursor(cursor: crate::UnityEngine::UIElements::Cursor);
        }
    }
}
