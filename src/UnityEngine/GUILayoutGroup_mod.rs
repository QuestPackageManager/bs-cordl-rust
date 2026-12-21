use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutGroup", feature = "UnityEngine+GUILayoutGroup")]
    class GUILayoutGroup: crate::UnityEngine::GUILayoutEntry {
        fields {
            pub entries: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GUILayoutEntry>>>,
            pub isVertical: bool,
            pub resetCoords: bool,
            pub spacing: f32,
            pub sameSize: bool,
            pub isWindow: bool,
            pub windowID: i32,
            pub m_Cursor: i32,
            pub m_StretchableCountX: i32,
            pub m_StretchableCountY: i32,
            pub m_UserSpecifiedWidth: bool,
            pub m_UserSpecifiedHeight: bool,
            pub m_ChildMinWidth: f32,
            pub m_ChildMaxWidth: f32,
            pub m_ChildMinHeight: f32,
            pub m_ChildMaxHeight: f32,
            pub m_MarginLeft: i32,
            pub m_MarginRight: i32,
            pub m_MarginTop: i32,
            pub m_MarginBottom: i32,
        }
        methods {
            inst fn Add(e: __il::Gc<crate::UnityEngine::GUILayoutEntry>);
            virtual(13) fn ApplyOptions(options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            virtual(12) fn ApplyStyleSettings(style: __il::Gc<crate::UnityEngine::GUIStyle>);
            virtual(9) fn CalcHeight();
            virtual(8) fn CalcWidth();
            inst fn GetNext() -> __il::Gc<crate::UnityEngine::GUILayoutEntry>;
            ctor fn New();
            inst fn ResetCursor();
            virtual(10) fn SetHorizontal(x: f32, width: f32);
            virtual(11) fn SetVertical(y: f32, height: f32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_marginBottom() -> i32;
            virtual(4) fn get_marginLeft() -> i32;
            virtual(5) fn get_marginRight() -> i32;
            virtual(6) fn get_marginTop() -> i32;
        }
    }
}
