use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerObject")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerObject", feature = "UnityEngine+Rendering+UI+DebugUIHandlerObject")]
    class DebugUIHandlerObject: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
        }
        methods {
            ctor fn New();
            virtual(7) fn OnDeselection();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn _ctor() = ".ctor";
        }
    }
}
