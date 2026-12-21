use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIWordWrapSizer")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIWordWrapSizer", feature = "UnityEngine+GUIWordWrapSizer")]
    class GUIWordWrapSizer: crate::UnityEngine::GUILayoutEntry {
        fields {
            pub m_Content: __il::Gc<crate::UnityEngine::GUIContent>,
            pub m_ForcedMinHeight: f32,
            pub m_ForcedMaxHeight: f32,
        }
        methods {
            virtual(9) fn CalcHeight();
            virtual(8) fn CalcWidth();
            ctor fn New(style: __il::Gc<crate::UnityEngine::GUIStyle>, content: __il::Gc<crate::UnityEngine::GUIContent>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            inst fn _ctor(style: __il::Gc<crate::UnityEngine::GUIStyle>, content: __il::Gc<crate::UnityEngine::GUIContent>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = ".ctor";
        }
    }
}
