use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerFloatField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerFloatField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerFloatField")]
    class DebugUIHandlerFloatField: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_FloatField>,
        }
        methods {
            inst fn ChangeValue(fast: bool, multiplier: f32);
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
