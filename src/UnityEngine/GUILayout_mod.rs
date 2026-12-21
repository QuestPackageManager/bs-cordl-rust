use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUILayout")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayout", feature = "UnityEngine+GUILayout")]
    class GUILayout: __il::Il2CppObject {
        methods {
            static fn BeginArea_GUIContent_GUIStyle1(screenRect: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>) = "BeginArea";
            static fn BeginArea_Rect0(screenRect: crate::UnityEngine::Rect) = "BeginArea";
            static fn BeginHorizontal_GUIContent_GUIStyle_Il2CppArray1(content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = "BeginHorizontal";
            static fn BeginHorizontal_Il2CppArray0(options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = "BeginHorizontal";
            static fn BeginVertical_GUIContent_GUIStyle_Il2CppArray1(content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = "BeginVertical";
            static fn BeginVertical_Il2CppArray0(options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) = "BeginVertical";
            static fn DoLabel(content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            static fn EndArea();
            static fn EndVertical();
            static fn Height(height: f32) -> __il::Gc<crate::UnityEngine::GUILayoutOption>;
            static fn Label(text: __il::Gc<__il::Il2CppString>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            static fn Space(pixels: f32);
            static fn Width(width: f32) -> __il::Gc<crate::UnityEngine::GUILayoutOption>;
        }
    }
}
