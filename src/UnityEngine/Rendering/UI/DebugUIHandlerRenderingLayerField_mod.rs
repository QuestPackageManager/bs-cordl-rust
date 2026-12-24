use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerRenderingLayerField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerRenderingLayerField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerRenderingLayerField")]
    class DebugUIHandlerRenderingLayerField: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueToggle: __il::Gc<crate::UnityEngine::Rendering::UI::UIFoldout>,
            pub toggles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectToggle>>>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_RenderingLayerField>,
            pub m_Container: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerContainer>,
        }
        methods {
            inst fn GetValue(index: i32) -> bool;
            ctor fn New();
            virtual(12) fn Next() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            virtual(8) fn OnAction();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(7) fn OnDeselection();
            virtual(9) fn OnIncrement(fast: bool);
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn SetValue(index: i32, value: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn _ctor() = ".ctor";
        }
    }
}
