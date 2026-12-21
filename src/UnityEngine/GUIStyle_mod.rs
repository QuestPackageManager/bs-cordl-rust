use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIStyle")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIStyle", feature = "UnityEngine+GUIStyle")]
    class GUIStyle: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Normal: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_Hover: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_Active: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_Focused: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_OnNormal: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_OnHover: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_OnActive: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_OnFocused: __il::Gc<crate::UnityEngine::GUIStyleState>,
            pub m_Border: __il::Gc<crate::UnityEngine::RectOffset>,
            pub m_Padding: __il::Gc<crate::UnityEngine::RectOffset>,
            pub m_Margin: __il::Gc<crate::UnityEngine::RectOffset>,
            pub m_Overflow: __il::Gc<crate::UnityEngine::RectOffset>,
            pub m_Name: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+GUIStyle+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::GUIStyle_BindingsMarshaller;
        }
        methods {
            inst fn CalcHeight(content: __il::Gc<crate::UnityEngine::GUIContent>, width: f32) -> f32;
            inst fn CalcMinMaxWidth(content: __il::Gc<crate::UnityEngine::GUIContent>, minWidth: __il::ByRefMut<f32>, maxWidth: __il::ByRefMut<f32>);
            inst fn CalcSizeWithConstraints(content: __il::Gc<crate::UnityEngine::GUIContent>, constraints: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn Draw__cordl_bool__cordl_bool__cordl_bool__cordl_bool0(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, isHover: bool, isActive: bool, on: bool, hasKeyboardFocus: bool) = "Draw";
            inst fn Draw_i32_1(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, controlID: i32) = "Draw";
            inst fn Draw_i32__cordl_bool__cordl_bool2(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, controlID: i32, on: bool, hover: bool) = "Draw";
            inst fn Draw_i32__cordl_bool__cordl_bool__cordl_bool__cordl_bool3(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, controlId: i32, isHover: bool, isActive: bool, on: bool, hasKeyboardFocus: bool) = "Draw";
            static fn EmptyManagedCache();
            virtual(1) fn Finalize();
            inst fn GetCursorPixelPosition(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, cursorStringIndex: i32) -> crate::UnityEngine::Vector2;
            static fn GetDefaultFont() -> __il::Gc<crate::UnityEngine::Font>;
            static fn GetDefaultFont_Injected() -> crate::System::IntPtr;
            static fn GetDimensions(style: __il::Gc<crate::UnityEngine::GUIStyle>, color: crate::UnityEngine::Color, content: __il::Gc<__il::Il2CppString>, rect: crate::UnityEngine::Rect, dimensions: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn GetLineHeight(style: __il::Gc<crate::UnityEngine::GUIStyle>, lineHeight: __il::ByRefMut<f32>);
            static fn GetMeshInfo(style: __il::Gc<crate::UnityEngine::GUIStyle>, color: crate::UnityEngine::Color, content: __il::Gc<__il::Il2CppString>, rect: crate::UnityEngine::Rect, meshInfos: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::TextCore::Text::MeshInfoBindings>>>, dimensions: __il::ByRefMut<crate::UnityEngine::Vector2>, generationId: __il::ByRefMut<i32>);
            inst fn GetPreferredSize(content: __il::Gc<__il::Il2CppString>, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector2;
            inst fn GetRectOffsetPtr(idx: i32) -> crate::System::IntPtr;
            static fn GetRectOffsetPtr_Injected(_unity_self: crate::System::IntPtr, idx: i32) -> crate::System::IntPtr;
            inst fn GetStyleStatePtr(idx: i32) -> crate::System::IntPtr;
            static fn GetStyleStatePtr_Injected(_unity_self: crate::System::IntPtr, idx: i32) -> crate::System::IntPtr;
            inst fn Internal_CalcHeight(content: __il::Gc<crate::UnityEngine::GUIContent>, width: f32) -> f32;
            static fn Internal_CalcHeight_Injected(_unity_self: crate::System::IntPtr, content: __il::Gc<crate::UnityEngine::GUIContent>, width: f32) -> f32;
            inst fn Internal_CalcMinMaxWidth(content: __il::Gc<crate::UnityEngine::GUIContent>) -> crate::UnityEngine::Vector2;
            static fn Internal_CalcMinMaxWidth_Injected(_unity_self: crate::System::IntPtr, content: __il::Gc<crate::UnityEngine::GUIContent>, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn Internal_CalcSizeWithConstraints(content: __il::Gc<crate::UnityEngine::GUIContent>, maxSize: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn Internal_CalcSizeWithConstraints_Injected(_unity_self: crate::System::IntPtr, content: __il::Gc<crate::UnityEngine::GUIContent>, maxSize: __il::ByRef<crate::UnityEngine::Vector2>, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn Internal_Create(_cordl_self: __il::Gc<crate::UnityEngine::GUIStyle>) -> crate::System::IntPtr;
            static fn Internal_Destroy(_cordl_self: crate::System::IntPtr);
            static fn Internal_DestroyTextGenerator(meshInfoId: i32);
            inst fn Internal_Draw(screenRect: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, isHover: bool, isActive: bool, on: bool, hasKeyboardFocus: bool);
            inst fn Internal_Draw2(position: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, controlID: i32, on: bool);
            static fn Internal_Draw2_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Rect>, content: __il::Gc<crate::UnityEngine::GUIContent>, controlID: i32, on: bool);
            static fn Internal_Draw_Injected(_unity_self: crate::System::IntPtr, screenRect: __il::ByRef<crate::UnityEngine::Rect>, content: __il::Gc<crate::UnityEngine::GUIContent>, isHover: bool, isActive: bool, on: bool, hasKeyboardFocus: bool);
            inst fn Internal_GetTextRectOffset(screenRect: crate::UnityEngine::Rect, content: __il::Gc<crate::UnityEngine::GUIContent>, textSize: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn Internal_GetTextRectOffset_Injected(_unity_self: crate::System::IntPtr, screenRect: __il::ByRef<crate::UnityEngine::Rect>, content: __il::Gc<crate::UnityEngine::GUIContent>, textSize: __il::ByRef<crate::UnityEngine::Vector2>, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn IsTooltipActive(tooltip: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsTooltipActive_Injected(tooltip: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            ctor fn New();
            static fn SetDefaultFont(font: __il::Gc<crate::UnityEngine::Font>);
            static fn SetDefaultFont_Injected(font: crate::System::IntPtr);
            static fn SetMouseTooltip(tooltip: __il::Gc<__il::Il2CppString>, screenRect: crate::UnityEngine::Rect);
            static fn SetMouseTooltip_Injected(tooltip: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, screenRect: __il::ByRef<crate::UnityEngine::Rect>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn get_Internal_clipOffset() -> crate::UnityEngine::Vector2;
            static fn get_Internal_clipOffset_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_alignment() -> crate::UnityEngine::TextAnchor;
            static fn get_alignment_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextAnchor;
            inst fn get_clipping() -> crate::UnityEngine::TextClipping;
            static fn get_clipping_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextClipping;
            inst fn get_fixedHeight() -> f32;
            static fn get_fixedHeight_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_fixedWidth() -> f32;
            static fn get_fixedWidth_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_font() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_fontSize() -> i32;
            static fn get_fontSize_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_fontStyle() -> crate::UnityEngine::FontStyle;
            static fn get_fontStyle_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::FontStyle;
            static fn get_font_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_imagePosition() -> crate::UnityEngine::ImagePosition;
            static fn get_imagePosition_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::ImagePosition;
            inst fn get_isHeightDependantOnWidth() -> bool;
            inst fn get_lineHeight() -> f32;
            inst fn get_margin() -> __il::Gc<crate::UnityEngine::RectOffset>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            static fn get_none() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_normal() -> __il::Gc<crate::UnityEngine::GUIStyleState>;
            inst fn get_padding() -> __il::Gc<crate::UnityEngine::RectOffset>;
            inst fn get_rawName() -> __il::Gc<__il::Il2CppString>;
            static fn get_rawName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_richText() -> bool;
            static fn get_richText_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_stretchHeight() -> bool;
            static fn get_stretchHeight_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_stretchWidth() -> bool;
            static fn get_stretchWidth_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_wordWrap() -> bool;
            static fn get_wordWrap_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn set_alignment(value: crate::UnityEngine::TextAnchor);
            static fn set_alignment_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextAnchor);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_rawName(value: __il::Gc<__il::Il2CppString>);
            static fn set_rawName_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn set_stretchHeight(value: bool);
            static fn set_stretchHeight_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_stretchWidth(value: bool);
            static fn set_stretchWidth_Injected(_unity_self: crate::System::IntPtr, value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUIStyle+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIStyle/BindingsMarshaller", feature = "UnityEngine+GUIStyle+BindingsMarshaller")]
    class GUIStyle_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(guiStyle: __il::Gc<crate::UnityEngine::GUIStyle>) -> crate::System::IntPtr;
        }
    }
}
