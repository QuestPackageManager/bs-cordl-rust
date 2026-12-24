use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerWidget")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerWidget", feature = "UnityEngine+Rendering+UI+DebugUIHandlerWidget")]
    class DebugUIHandlerWidget: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub colorDefault: crate::UnityEngine::Color,
            pub colorSelected: crate::UnityEngine::Color,
            pub _parentUIHandler_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>,
            pub _previousUIHandler_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>,
            pub _nextUIHandler_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>,
            pub m_Widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>,
        }
        methods {
            inst fn CastWidget<T>() -> T;
            inst fn GetWidget() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            ctor fn New();
            virtual(12) fn Next() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            virtual(8) fn OnAction();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(7) fn OnDeselection();
            virtual(4) fn OnEnable();
            virtual(9) fn OnIncrement(fast: bool);
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            virtual(11) fn Previous() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn _ctor() = ".ctor";
            inst fn get_nextUIHandler() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn get_parentUIHandler() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn get_previousUIHandler() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn set_nextUIHandler(value: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn set_parentUIHandler(value: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn set_previousUIHandler(value: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
        }
    }
}
