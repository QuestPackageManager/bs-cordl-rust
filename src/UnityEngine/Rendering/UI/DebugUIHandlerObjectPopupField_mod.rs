use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerObjectPopupField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerObjectPopupField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerObjectPopupField")]
    class DebugUIHandlerObjectPopupField: crate::UnityEngine::Rendering::UI::DebugUIHandlerField_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_ObjectPopupField>>, marker = UnityObject {
        fields {
            pub m_Index: i32,
        }
        methods {
            inst fn ChangeSelectedObject();
            ctor fn New();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(9) fn OnIncrement(fast: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            virtual(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
