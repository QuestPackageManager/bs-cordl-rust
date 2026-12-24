use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerMessageBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerMessageBox", feature = "UnityEngine+Rendering+UI+DebugUIHandlerMessageBox")]
    class DebugUIHandlerMessageBox: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_MessageBox>,
        }
        methods {
            ctor fn New();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
