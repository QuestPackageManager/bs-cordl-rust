use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerPanel", feature = "UnityEngine+Rendering+UI+DebugUIHandlerPanel")]
    class DebugUIHandlerPanel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub scrollRect: __il::Gc<crate::UnityEngine::UI::ScrollRect>,
            pub viewport: __il::Gc<crate::UnityEngine::RectTransform>,
            pub Canvas: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerCanvas>,
            pub m_ScrollTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_ContentTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_MaskTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_ScrollTarget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>,
            pub m_Panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>,
        }
        methods {
            inst fn GetFirstItem() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn GetPanel() -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>;
            inst fn GetYPosInScroll(target: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            ctor fn New();
            inst fn OnEnable();
            inst fn OnScrollbarClicked();
            inst fn ResetDebugManager();
            inst fn SelectNextItem();
            inst fn SelectPreviousItem();
            inst fn SetPanel(panel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
            inst fn SetScrollTarget(target: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>);
            inst fn UpdateScroll();
            inst fn _ctor() = ".ctor";
        }
    }
}
