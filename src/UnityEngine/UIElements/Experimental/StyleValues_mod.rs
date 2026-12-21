use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Experimental+StyleValues")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Experimental", "StyleValues", feature = "UnityEngine+UIElements+Experimental+StyleValues")]
    struct StyleValues {
        fields {
            pub m_StyleValues: __il::Gc<crate::UnityEngine::UIElements::StyleValueCollection>,
        }
        methods {
            inst fn SetValue_Color1(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, value: crate::UnityEngine::Color) = "SetValue";
            inst fn SetValue_f32_0(id: crate::UnityEngine::UIElements::StyleSheets::StylePropertyId, value: f32) = "SetValue";
            inst fn Values() -> __il::Gc<crate::UnityEngine::UIElements::StyleValueCollection>;
            inst fn get_paddingTop() -> f32;
            inst fn set_backgroundColor(value: crate::UnityEngine::Color);
            inst fn set_borderBottomLeftRadius(value: f32);
            inst fn set_borderBottomRightRadius(value: f32);
            inst fn set_borderBottomWidth(value: f32);
            inst fn set_borderColor(value: crate::UnityEngine::Color);
            inst fn set_borderLeftWidth(value: f32);
            inst fn set_borderRightWidth(value: f32);
            inst fn set_borderTopLeftRadius(value: f32);
            inst fn set_borderTopRightRadius(value: f32);
            inst fn set_borderTopWidth(value: f32);
            inst fn set_bottom(value: f32);
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_flexGrow(value: f32);
            inst fn set_flexShrink(value: f32);
            inst fn set_height(value: f32);
            inst fn set_left(value: f32);
            inst fn set_marginBottom(value: f32);
            inst fn set_marginLeft(value: f32);
            inst fn set_marginRight(value: f32);
            inst fn set_marginTop(value: f32);
            inst fn set_opacity(value: f32);
            inst fn set_paddingBottom(value: f32);
            inst fn set_paddingLeft(value: f32);
            inst fn set_paddingRight(value: f32);
            inst fn set_paddingTop(value: f32);
            inst fn set_right(value: f32);
            inst fn set_top(value: f32);
            inst fn set_unityBackgroundImageTintColor(value: crate::UnityEngine::Color);
            inst fn set_width(value: f32);
        }
    }
}
