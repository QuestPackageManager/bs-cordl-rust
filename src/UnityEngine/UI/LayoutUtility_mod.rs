use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+LayoutUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "LayoutUtility", feature = "UnityEngine+UI+LayoutUtility")]
    class LayoutUtility: __il::Il2CppObject {
        methods {
            static fn GetFlexibleHeight(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            static fn GetFlexibleSize(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32) -> f32;
            static fn GetFlexibleWidth(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            static fn GetLayoutProperty_ByRefMut1(rect: __il::Gc<crate::UnityEngine::RectTransform>, property: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UI::ILayoutElement>, f32>>, defaultValue: f32, source: __il::ByRefMut<__il::Gc<crate::UnityEngine::UI::ILayoutElement>>) -> f32 = "GetLayoutProperty";
            static fn GetLayoutProperty_RectTransform_Func_2_f32_0(rect: __il::Gc<crate::UnityEngine::RectTransform>, property: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::UI::ILayoutElement>, f32>>, defaultValue: f32) -> f32 = "GetLayoutProperty";
            static fn GetMinHeight(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            static fn GetMinSize(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32) -> f32;
            static fn GetMinWidth(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            static fn GetPreferredHeight(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
            static fn GetPreferredSize(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32) -> f32;
            static fn GetPreferredWidth(rect: __il::Gc<crate::UnityEngine::RectTransform>) -> f32;
        }
    }
}
