use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutEntry")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutEntry", feature = "UnityEngine+GUILayoutEntry")]
    class GUILayoutEntry: __il::Il2CppObject {
        fields {
            pub minWidth: f32,
            pub maxWidth: f32,
            pub minHeight: f32,
            pub maxHeight: f32,
            pub rect: crate::UnityEngine::Rect,
            pub stretchWidth: i32,
            pub stretchHeight: i32,
            pub consideredForMargin: bool,
            pub m_Style: __il::Gc<crate::UnityEngine::GUIStyle>,
        }
        methods {
            virtual(13) fn ApplyOptions(options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            virtual(12) fn ApplyStyleSettings(style: __il::Gc<crate::UnityEngine::GUIStyle>);
            virtual(9) fn CalcHeight();
            virtual(8) fn CalcWidth();
            ctor fn New_Il2CppArray1(_minWidth: f32, _maxWidth: f32, _minHeight: f32, _maxHeight: f32, _style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            ctor fn New_f32_f32_f32_f32_GUIStyle0(_minWidth: f32, _maxWidth: f32, _minHeight: f32, _maxHeight: f32, _style: __il::Gc<crate::UnityEngine::GUIStyle>);
            virtual(10) fn SetHorizontal(x: f32, width: f32);
            virtual(11) fn SetVertical(y: f32, height: f32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray1(_minWidth: f32, _maxWidth: f32, _minHeight: f32, _maxHeight: f32, _style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = ".ctor";
            inst fn _ctor_f32_f32_f32_f32_GUIStyle0(_minWidth: f32, _maxWidth: f32, _minHeight: f32, _maxHeight: f32, _style: __il::Gc<crate::UnityEngine::GUIStyle>) = ".ctor";
            virtual(7) fn get_marginBottom() -> i32;
            inst fn get_marginHorizontal() -> i32;
            virtual(4) fn get_marginLeft() -> i32;
            virtual(5) fn get_marginRight() -> i32;
            virtual(6) fn get_marginTop() -> i32;
            inst fn get_marginVertical() -> i32;
            inst fn get_style() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn set_style(value: __il::Gc<crate::UnityEngine::GUIStyle>);
        }
    }
}
