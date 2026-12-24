use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerButton")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerButton", feature = "UnityEngine+Rendering+UI+DebugUIHandlerButton")]
    class DebugUIHandlerButton: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Button>,
        }
        methods {
            ctor fn New();
            virtual(8) fn OnAction();
            virtual(7) fn OnDeselection();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn _ctor() = ".ctor";
        }
    }
}
