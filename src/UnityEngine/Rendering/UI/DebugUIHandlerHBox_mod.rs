use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerHBox")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerHBox", feature = "UnityEngine+Rendering+UI+DebugUIHandlerHBox")]
    class DebugUIHandlerHBox: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub m_Container: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerContainer>,
        }
        methods {
            ctor fn New();
            virtual(12) fn Next() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn _ctor() = ".ctor";
        }
    }
}
