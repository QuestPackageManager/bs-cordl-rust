use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerValueTuple")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerValueTuple", feature = "UnityEngine+Rendering+UI+DebugUIHandlerValueTuple")]
    class DebugUIHandlerValueTuple: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_ValueTuple>,
            pub valueElements: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Text>>>,
            pub m_Timer: f32,
        }
        consts {
            k_XOffset: f32 = 230f32;
        }
        methods {
            ctor fn New();
            virtual(7) fn OnDeselection();
            virtual(4) fn OnEnable();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn Update();
            virtual(13) fn UpdateValueLabels();
            inst fn _ctor() = ".ctor";
        }
    }
}
