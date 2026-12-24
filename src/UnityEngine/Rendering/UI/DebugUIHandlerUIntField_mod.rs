use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerUIntField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerUIntField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerUIntField")]
    class DebugUIHandlerUIntField: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_UIntField>,
        }
        methods {
            inst fn ChangeValue(fast: bool, multiplier: i32);
            ctor fn New();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(7) fn OnDeselection();
            virtual(9) fn OnIncrement(fast: bool);
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
