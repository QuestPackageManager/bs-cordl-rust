use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerCanvas")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerCanvas", feature = "UnityEngine+Rendering+UI+DebugUIHandlerCanvas")]
    class DebugUIHandlerCanvas: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_DebugTreeState: i32,
            pub m_PrefabsMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::Transform>>>,
            pub panelPrefab: __il::Gc<crate::UnityEngine::Transform>,
            pub prefabs: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIPrefabBundle>>>,
            pub m_UIPanels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerPanel>>>,
            pub m_SelectedPanel: i32,
            pub m_SelectedWidget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>,
            pub m_CurrentQueryPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn ActivatePanel(index: i32, selectedWidget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn ActivateSelection();
            inst fn ChangeSelection(widget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>, fromNext: bool);
            inst fn ChangeSelectionValue(multiplier: f32);
            inst fn GetWidgetFromPath(queryPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn HandleInput();
            ctor fn New();
            inst fn OnEnable();
            inst fn Rebuild();
            inst fn RequestHierarchyReset();
            inst fn ResetAllHierarchy();
            inst fn SelectNextItem();
            inst fn SelectNextPanel();
            inst fn SelectPreviousItem();
            inst fn SelectPreviousPanel();
            inst fn SetScrollTarget(widget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn Traverse(container: __il::Gc<crate::UnityEngine::Rendering::DebugUI_IContainer>, parentTransform: __il::Gc<crate::UnityEngine::Transform>, parentUIHandler: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>, selectedHandler: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
