use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUI")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUI", feature = "UnityEngine+GUI")]
    class GUI: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+GUI+WindowFunction")]
            pub WindowFunction = crate::UnityEngine::GUI_WindowFunction;
        }
        methods {
            static fn BeginGroup_Rect_GUIContent_GUIStyle0(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>) = "BeginGroup";
            static fn BeginGroup_Vector2_1(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>, scrollOffset: crate::UnityEngine::Vector2) = "BeginGroup";
            static fn Box_GUIContent_GUIStyle1(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>) = "Box";
            static fn Box_Il2CppString0(position: crate::UnityEngine::Rect, text: __il::Gc<__il::Il2CppString>) = "Box";
            static fn CallWindowDelegate(func: __il::Gc<crate::UnityEngine::GUI_WindowFunction>, id: i32, instanceID: i32, _skin: __il::Gc<crate::UnityEngine::GUISkin>, forceRect: i32, width: f32, height: f32, style: __il::Gc<crate::UnityEngine::GUIStyle>);
            static fn DoLabel(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>);
            static fn DoSetSkin(newSkin: __il::Gc<crate::UnityEngine::GUISkin>);
            static fn EndGroup();
            static fn Label_GUIContent_GUIStyle1(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, style: __il::Gc<crate::UnityEngine::GUIStyle>) = "Label";
            static fn Label_Il2CppString0(position: crate::UnityEngine::Rect, text: __il::Gc<__il::Il2CppString>) = "Label";
            static fn get_backgroundColor() -> crate::UnityEngine::Color;
            static fn get_backgroundColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_changed() -> bool;
            static fn get_color() -> crate::UnityEngine::Color;
            static fn get_color_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_contentColor() -> crate::UnityEngine::Color;
            static fn get_contentColor_Injected(ret: __il::ByRefMut<crate::UnityEngine::Color>);
            static fn get_enabled() -> bool;
            static fn get_matrix() -> crate::UnityEngine::Matrix4x4;
            static fn get_scrollViewStates() -> __il::Gc<crate::UnityEngineInternal::GenericStack>;
            static fn get_skin() -> __il::Gc<crate::UnityEngine::GUISkin>;
            static fn set_backgroundColor(value: crate::UnityEngine::Color);
            static fn set_backgroundColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_changed(value: bool);
            static fn set_color(value: crate::UnityEngine::Color);
            static fn set_color_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_contentColor(value: crate::UnityEngine::Color);
            static fn set_contentColor_Injected(value: __il::ByRef<crate::UnityEngine::Color>);
            static fn set_enabled(value: bool);
            static fn set_matrix(value: crate::UnityEngine::Matrix4x4);
            static fn set_nextScrollStepTime(value: crate::System::DateTime);
            static fn set_skin(value: __il::Gc<crate::UnityEngine::GUISkin>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUI+WindowFunction")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUI/WindowFunction", feature = "UnityEngine+GUI+WindowFunction")]
    class GUI_WindowFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(id: i32);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
