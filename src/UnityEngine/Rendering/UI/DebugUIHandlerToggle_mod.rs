use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerToggle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerToggle", feature = "UnityEngine+Rendering+UI+DebugUIHandlerToggle")]
    class DebugUIHandlerToggle: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub checkmarkImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_BoolField>,
        }
        methods {
            ctor fn New();
            virtual(8) fn OnAction();
            virtual(7) fn OnDeselection();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn OnToggleValueChanged(value: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            virtual(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
