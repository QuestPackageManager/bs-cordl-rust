use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CursorManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CursorManager", feature = "UnityEngine+UIElements+CursorManager")]
    class CursorManager: __il::Il2CppObject {
        implements {
            crate::UnityEngine::UIElements::ICursorManager,
        }
        fields {
            pub _isCursorOverriden_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn ResetCursor();
            inst fn SetCursor(cursor: crate::UnityEngine::UIElements::Cursor);
            inst fn _ctor() = ".ctor";
            inst fn get_isCursorOverriden() -> bool;
            inst fn set_isCursorOverriden(value: bool);
        }
    }
}
