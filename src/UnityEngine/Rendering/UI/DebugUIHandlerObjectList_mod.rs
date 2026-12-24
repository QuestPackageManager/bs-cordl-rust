use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerObjectList")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerObjectList", feature = "UnityEngine+Rendering+UI+DebugUIHandlerObjectList")]
    class DebugUIHandlerObjectList: crate::UnityEngine::Rendering::UI::DebugUIHandlerField_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_ObjectListField>>, marker = UnityObject {
        fields {
            pub m_Index: i32,
        }
        methods {
            ctor fn New();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(9) fn OnIncrement(fast: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            virtual(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
