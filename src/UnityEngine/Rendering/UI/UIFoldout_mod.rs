use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+UIFoldout")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "UIFoldout", feature = "UnityEngine+Rendering+UI+UIFoldout")]
    class UIFoldout: crate::UnityEngine::UI::Toggle, marker = UnityObject {
        fields {
            pub content: __il::Gc<crate::UnityEngine::GameObject>,
            pub arrowOpened: __il::Gc<crate::UnityEngine::GameObject>,
            pub arrowClosed: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn SetState__cordl_bool0(state: bool) = "SetState";
            inst fn SetState__cordl_bool1(state: bool, rebuildLayout: bool) = "SetState";
            virtual(6) fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
