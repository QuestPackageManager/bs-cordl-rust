use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutUtility", feature = "UnityEngine+GUILayoutUtility")]
    class GUILayoutUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+GUILayoutUtility+LayoutCache")]
            pub LayoutCache = crate::UnityEngine::GUILayoutUtility_LayoutCache;
        }
        methods {
            static fn Begin(instanceID: i32);
            static fn BeginContainer(cache: __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>);
            static fn BeginLayoutArea(style: __il::Gc<crate::UnityEngine::GUIStyle>, layoutType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::GUILayoutGroup>;
            static fn BeginLayoutGroup(style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>, layoutType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::GUILayoutGroup>;
            static fn BeginWindow(windowID: i32, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>);
            static fn CreateGUILayoutGroupInstanceOfType(LayoutType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::GUILayoutGroup>;
            static fn DoGetRect_GUIContent_GUIStyle_Il2CppArray0(content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) -> crate::UnityEngine::Rect = "DoGetRect";
            static fn DoGetRect_f32_f32_f32_f32_GUIStyle_Il2CppArray1(minWidth: f32, maxWidth: f32, minHeight: f32, maxHeight: f32, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) -> crate::UnityEngine::Rect = "DoGetRect";
            static fn EndLayoutArea();
            static fn EndLayoutGroup();
            static fn GetLayoutCache(instanceID: i32, isWindow: bool) -> __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>;
            static fn GetRect_GUIContent_GUIStyle_Il2CppArray0(content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) -> crate::UnityEngine::Rect = "GetRect";
            static fn GetRect_f32_f32_GUIStyle_Il2CppArray1(width: f32, height: f32, style: __il::Gc<crate::UnityEngine::GUIStyle>, options: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUILayoutOption>>>) -> crate::UnityEngine::Rect = "GetRect";
            static fn Internal_GetWindowRect(windowID: i32) -> crate::UnityEngine::Rect;
            static fn Internal_GetWindowRect_Injected(windowID: i32, ret: __il::ByRefMut<crate::UnityEngine::Rect>);
            static fn Internal_MoveWindow(windowID: i32, r: crate::UnityEngine::Rect);
            static fn Internal_MoveWindow_Injected(windowID: i32, r: __il::ByRef<crate::UnityEngine::Rect>);
            static fn Layout();
            static fn LayoutFreeGroup(toplevel: __il::Gc<crate::UnityEngine::GUILayoutGroup>);
            static fn LayoutFromContainer(w: f32, h: f32);
            static fn LayoutFromEditorWindow();
            static fn LayoutSingleGroup(i: __il::Gc<crate::UnityEngine::GUILayoutGroup>);
            static fn RemoveSelectedIdList(instanceID: i32, isWindow: bool);
            static fn SelectIDList(instanceID: i32, isWindow: bool) -> __il::Gc<crate::UnityEngine::GUILayoutUtility_LayoutCache>;
            static fn get_spaceStyle() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            static fn get_unbalancedgroupscount() -> i32;
            static fn set_unbalancedgroupscount(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUILayoutUtility+LayoutCache")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUILayoutUtility/LayoutCache", feature = "UnityEngine+GUILayoutUtility+LayoutCache")]
    class GUILayoutUtility_LayoutCache: __il::Il2CppObject {
        fields {
            pub _id_k__BackingField: i32,
            pub topLevel: __il::Gc<crate::UnityEngine::GUILayoutGroup>,
            pub layoutGroups: __il::Gc<crate::UnityEngineInternal::GenericStack>,
            pub windows: __il::Gc<crate::UnityEngine::GUILayoutGroup>,
        }
        methods {
            ctor fn New(instanceID: i32);
            inst fn ResetCursor();
            inst fn _ctor(instanceID: i32) = ".ctor";
            inst fn set_id(value: i32);
        }
    }
}
