use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerRow")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerRow", feature = "UnityEngine+Rendering+UI+DebugUIHandlerRow")]
    class DebugUIHandlerRow: crate::UnityEngine::Rendering::UI::DebugUIHandlerFoldout, marker = UnityObject {
        fields {
            pub m_Timer: f32,
        }
        methods {
            inst fn GetChild(index: i32) -> __il::Gc<crate::UnityEngine::GameObject>;
            inst fn IsActive(table: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Table>, index: i32, child: __il::Gc<crate::UnityEngine::GameObject>) -> bool;
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn TryGetChild(index: i32, child: __il::ByRefMut<__il::Gc<crate::UnityEngine::GameObject>>) -> bool;
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
