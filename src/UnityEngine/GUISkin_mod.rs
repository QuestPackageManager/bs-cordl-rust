use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUISkin")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUISkin", feature = "UnityEngine+GUISkin")]
    class GUISkin: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_Font: __il::Gc<crate::UnityEngine::Font>,
            pub m_box: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_button: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_toggle: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_label: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_textField: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_textArea: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_window: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalSlider: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalSliderThumb: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalSliderThumbExtent: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalSlider: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalSliderThumb: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalSliderThumbExtent: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_SliderMixed: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalScrollbar: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalScrollbarThumb: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalScrollbarLeftButton: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_horizontalScrollbarRightButton: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalScrollbar: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalScrollbarThumb: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalScrollbarUpButton: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_verticalScrollbarDownButton: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_ScrollView: __il::Gc<crate::UnityEngine::GUIStyle>,
            pub m_CustomStyles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIStyle>>>,
            pub m_Settings: __il::Gc<crate::UnityEngine::GUISettings>,
            pub m_Styles: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::UnityEngine::GUIStyle>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+GUISkin+SkinChangedDelegate")]
            pub SkinChangedDelegate = crate::UnityEngine::GUISkin_SkinChangedDelegate;
        }
        methods {
            inst fn Apply();
            inst fn BuildStyleCache();
            static fn CleanupRoots();
            inst fn FindStyle(styleName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetStyle(styleName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn MakeCurrent();
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_box() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_button() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_customStyles() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIStyle>>>;
            static fn get_error() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_font() -> __il::Gc<crate::UnityEngine::Font>;
            inst fn get_horizontalScrollbar() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalScrollbarLeftButton() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalScrollbarRightButton() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalScrollbarThumb() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalSlider() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalSliderThumb() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_horizontalSliderThumbExtent() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_label() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_scrollView() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_settings() -> __il::Gc<crate::UnityEngine::GUISettings>;
            inst fn get_sliderMixed() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_textArea() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_textField() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_toggle() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalScrollbar() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalScrollbarDownButton() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalScrollbarThumb() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalScrollbarUpButton() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalSlider() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalSliderThumb() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_verticalSliderThumbExtent() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn get_window() -> __il::Gc<crate::UnityEngine::GUIStyle>;
            inst fn set_box(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_button(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_customStyles(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIStyle>>>);
            inst fn set_font(value: __il::Gc<crate::UnityEngine::Font>);
            inst fn set_horizontalScrollbar(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalScrollbarLeftButton(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalScrollbarRightButton(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalScrollbarThumb(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalSlider(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalSliderThumb(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_horizontalSliderThumbExtent(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_label(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_scrollView(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_sliderMixed(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_textArea(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_textField(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_toggle(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalScrollbar(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalScrollbarDownButton(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalScrollbarThumb(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalScrollbarUpButton(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalSlider(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalSliderThumb(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_verticalSliderThumbExtent(value: __il::Gc<crate::UnityEngine::GUIStyle>);
            inst fn set_window(value: __il::Gc<crate::UnityEngine::GUIStyle>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+GUISkin+SkinChangedDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUISkin/SkinChangedDelegate", feature = "UnityEngine+GUISkin+SkinChangedDelegate")]
    class GUISkin_SkinChangedDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
