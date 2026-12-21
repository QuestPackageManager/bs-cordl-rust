use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUISettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUISettings", feature = "UnityEngine+GUISettings")]
    class GUISettings: __il::Il2CppObject {
        fields {
            pub m_DoubleClickSelectsWord: bool,
            pub m_TripleClickSelectsLine: bool,
            pub m_CursorColor: crate::UnityEngine::Color,
            pub m_CursorFlashSpeed: f32,
            pub m_SelectionColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
