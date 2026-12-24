use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerProgressBar")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerProgressBar", feature = "UnityEngine+Rendering+UI+DebugUIHandlerProgressBar")]
    class DebugUIHandlerProgressBar: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub progressBarRect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Value: __il::Gc<crate::UnityEngine::Rendering::DebugUI_ProgressBarValue>,
            pub m_Timer: f32,
        }
        methods {
            ctor fn New();
            virtual(7) fn OnDeselection();
            virtual(4) fn OnEnable();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn Update();
            inst fn UpdateValue();
            inst fn _ctor() = ".ctor";
        }
    }
}
