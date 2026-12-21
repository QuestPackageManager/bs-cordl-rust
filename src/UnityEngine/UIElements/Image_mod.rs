use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Image")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Image", feature = "UnityEngine+UIElements+Image")]
    class Image: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_ScaleMode: crate::UnityEngine::ScaleMode,
            pub m_Image: __il::Gc<crate::UnityEngine::Object>,
            pub m_UV: crate::UnityEngine::Rect,
            pub m_TintColor: crate::UnityEngine::Color,
            pub m_ImageIsInline: bool,
            pub m_ScaleModeIsInline: bool,
            pub m_TintColorIsInline: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+Image+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::Image_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+Image+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::Image_UxmlTraits;
        }
        methods {
            inst fn CalculateUV(srcRect: crate::UnityEngine::Rect);
            inst fn ClearProperty();
            virtual(137) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            inst fn GetSourceRect() -> crate::UnityEngine::Rect;
            inst fn GetTextureDisplaySize_Sprite1(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> crate::UnityEngine::Vector2 = "GetTextureDisplaySize";
            inst fn GetTextureDisplaySize_Texture0(texture: __il::Gc<crate::UnityEngine::Texture>) -> crate::UnityEngine::Vector2 = "GetTextureDisplaySize";
            ctor fn New();
            inst fn OnCustomStyleResolved(e: __il::Gc<crate::UnityEngine::UIElements::CustomStyleResolvedEvent>);
            inst fn OnGenerateVisualContent(mgc: __il::Gc<__il::Il2CppObject>);
            inst fn ReadCustomProperties(customStyleProvider: __il::Gc<crate::UnityEngine::UIElements::ICustomStyle>);
            inst fn SetCustomProperty(value: __il::Gc<crate::UnityEngine::Object>, binding: crate::UnityEngine::UIElements::BindingId);
            inst fn SetInlineProperty<T>(value: __il::Gc<crate::UnityEngine::Object>, binding: crate::UnityEngine::UIElements::BindingId);
            inst fn SetScaleMode(mode: crate::UnityEngine::ScaleMode);
            inst fn SetTintColor(color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
            inst fn get_image() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_scaleMode() -> crate::UnityEngine::ScaleMode;
            inst fn get_source() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_sourceRect() -> crate::UnityEngine::Rect;
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_tintColor() -> crate::UnityEngine::Color;
            inst fn get_uv() -> crate::UnityEngine::Rect;
            inst fn get_vectorImage() -> __il::Gc<crate::UnityEngine::UIElements::VectorImage>;
            inst fn set_image(value: __il::Gc<crate::UnityEngine::Texture>);
            inst fn set_scaleMode(value: crate::UnityEngine::ScaleMode);
            inst fn set_source(value: __il::Gc<crate::UnityEngine::Object>);
            inst fn set_sourceRect(value: crate::UnityEngine::Rect);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_tintColor(value: crate::UnityEngine::Color);
            inst fn set_uv(value: crate::UnityEngine::Rect);
            inst fn set_vectorImage(value: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Image+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Image/UxmlFactory", feature = "UnityEngine+UIElements+Image+UxmlFactory")]
    class Image_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::Image>, __il::Gc<crate::UnityEngine::UIElements::Image_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Image+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "Image/UxmlTraits", feature = "UnityEngine+UIElements+Image+UxmlTraits")]
    class Image_UxmlTraits: crate::UnityEngine::UIElements::VisualElement_UxmlTraits {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
