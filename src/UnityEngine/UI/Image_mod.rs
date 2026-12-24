use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Image")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image", feature = "UnityEngine+UI+Image")]
    class Image: crate::UnityEngine::UI::MaskableGraphic, marker = UnityObject {
        implements {
            crate::UnityEngine::ICanvasRaycastFilter,
            crate::UnityEngine::ISerializationCallbackReceiver,
            crate::UnityEngine::UI::ILayoutElement,
        }
        fields {
            pub m_Sprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_OverrideSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub m_Type: crate::UnityEngine::UI::Image_Type,
            pub m_PreserveAspect: bool,
            pub m_FillCenter: bool,
            pub m_FillMethod: crate::UnityEngine::UI::Image_FillMethod,
            pub m_FillAmount: f32,
            pub m_FillClockwise: bool,
            pub m_FillOrigin: i32,
            pub m_AlphaHitTestMinimumThreshold: f32,
            pub m_Tracked: bool,
            pub m_UseSpriteMesh: bool,
            pub m_PixelsPerUnitMultiplier: f32,
            pub m_CachedReferencePixelsPerUnit: f32,
            pub m_SecondaryTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>,
        }
        types {
            #[cfg(feature = "UnityEngine+UI+Image+FillMethod")]
            pub FillMethod = crate::UnityEngine::UI::Image_FillMethod;
            #[cfg(feature = "UnityEngine+UI+Image+Origin180")]
            pub Origin180 = crate::UnityEngine::UI::Image_Origin180;
            #[cfg(feature = "UnityEngine+UI+Image+Origin360")]
            pub Origin360 = crate::UnityEngine::UI::Image_Origin360;
            #[cfg(feature = "UnityEngine+UI+Image+Origin90")]
            pub Origin90 = crate::UnityEngine::UI::Image_Origin90;
            #[cfg(feature = "UnityEngine+UI+Image+OriginHorizontal")]
            pub OriginHorizontal = crate::UnityEngine::UI::Image_OriginHorizontal;
            #[cfg(feature = "UnityEngine+UI+Image+OriginVertical")]
            pub OriginVertical = crate::UnityEngine::UI::Image_OriginVertical;
            #[cfg(feature = "UnityEngine+UI+Image+Type")]
            pub Type = crate::UnityEngine::UI::Image_Type;
        }
        methods {
            static fn AddQuad_Il2CppArray_Color32_Il2CppArray0(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, quadPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, color: crate::UnityEngine::Color32, quadUVs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>) = "AddQuad";
            static fn AddQuad_Vector2_Vector2_Color32_Vector2_Vector2_1(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color: crate::UnityEngine::Color32, uvMin: crate::UnityEngine::Vector2, uvMax: crate::UnityEngine::Vector2) = "AddQuad";
            virtual(79) fn CalculateLayoutInputHorizontal();
            virtual(80) fn CalculateLayoutInputVertical();
            inst fn CheckSecondaryTexturesChanged_ByRefMut1(sprite: __il::Gc<crate::UnityEngine::Sprite>, newSecondaryTextures: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>>) -> bool = "CheckSecondaryTexturesChanged";
            inst fn CheckSecondaryTexturesChanged_Sprite0(sprite: __il::Gc<crate::UnityEngine::Sprite>) -> bool = "CheckSecondaryTexturesChanged";
            static fn ClearArray(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>>);
            inst fn DisableSpriteOptimizations();
            inst fn GenerateFilledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>, preserveAspect: bool);
            inst fn GenerateSimpleSprite(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>, lPreserveAspect: bool);
            inst fn GenerateSlicedSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn GenerateSprite(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>, lPreserveAspect: bool);
            inst fn GenerateTiledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn GetAdjustedBorders(border: crate::UnityEngine::Vector4, adjustedRect: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector4;
            inst fn GetDrawingDimensions(shouldPreserveAspect: bool) -> crate::UnityEngine::Vector4;
            virtual(88) fn IsRaycastLocationValid(screenPoint: crate::UnityEngine::Vector2, eventCamera: __il::Gc<crate::UnityEngine::Camera>) -> bool;
            inst fn MapCoordinate(local: crate::UnityEngine::Vector2, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector2;
            ctor fn New();
            virtual(78) fn OnAfterDeserialize();
            virtual(77) fn OnBeforeSerialize();
            virtual(15) fn OnCanvasHierarchyChanged();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(44) fn OnPopulateMesh(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn PreserveSpriteAspectRatio(rect: __il::ByRefMut<crate::UnityEngine::Rect>, spriteSize: crate::UnityEngine::Vector2);
            static fn RadialCut_Il2CppArray0(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, uv: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, fill: f32, invert: bool, corner: i32) -> bool = "RadialCut";
            static fn RadialCut_f32_1(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, cos: f32, sin: f32, invert: bool, corner: i32) = "RadialCut";
            static fn RebuildImage(spriteAtlas: __il::Gc<crate::UnityEngine::U2D::SpriteAtlas>);
            virtual(45) fn SetNativeSize();
            inst fn SetSecondaryTextures(renderer: __il::Gc<crate::UnityEngine::CanvasRenderer>);
            static fn TrackImage(g: __il::Gc<crate::UnityEngine::UI::Image>);
            inst fn TrackSprite();
            static fn UnTrackImage(g: __il::Gc<crate::UnityEngine::UI::Image>);
            virtual(40) fn UpdateMaterial();
            static fn _CheckSecondaryTexturesChanged_g__Compare_93_0(array1: __il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>, array2: __il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>) -> bool = "<CheckSecondaryTexturesChanged>g__Compare|93_0";
            inst fn _ctor() = ".ctor";
            inst fn _set_sprite_g__ResetAlphaHitThresholdIfNeeded_11_0() = "<set_sprite>g__ResetAlphaHitThresholdIfNeeded|11_0";
            inst fn _set_sprite_g__SpriteSupportsAlphaHitTest_11_1() -> bool = "<set_sprite>g__SpriteSupportsAlphaHitTest|11_1";
            inst fn get_activeSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_alphaHitTestMinimumThreshold() -> f32;
            static fn get_defaultETC1GraphicMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_eventAlphaThreshold() -> f32;
            inst fn get_fillAmount() -> f32;
            inst fn get_fillCenter() -> bool;
            inst fn get_fillClockwise() -> bool;
            inst fn get_fillMethod() -> crate::UnityEngine::UI::Image_FillMethod;
            inst fn get_fillOrigin() -> i32;
            virtual(86) fn get_flexibleHeight() -> f32;
            virtual(83) fn get_flexibleWidth() -> f32;
            inst fn get_hasBorder() -> bool;
            virtual(87) fn get_layoutPriority() -> i32;
            virtual(35) fn get_mainTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            virtual(32) fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(84) fn get_minHeight() -> f32;
            virtual(81) fn get_minWidth() -> f32;
            inst fn get_multipliedPixelsPerUnit() -> f32;
            inst fn get_overrideSprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_pixelsPerUnit() -> f32;
            inst fn get_pixelsPerUnitMultiplier() -> f32;
            virtual(85) fn get_preferredHeight() -> f32;
            virtual(82) fn get_preferredWidth() -> f32;
            inst fn get_preserveAspect() -> bool;
            inst fn get_secondaryTextures() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::SecondarySpriteTexture>>;
            inst fn get_sprite() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_type() -> crate::UnityEngine::UI::Image_Type;
            inst fn get_useSpriteMesh() -> bool;
            inst fn set_alphaHitTestMinimumThreshold(value: f32);
            inst fn set_eventAlphaThreshold(value: f32);
            inst fn set_fillAmount(value: f32);
            inst fn set_fillCenter(value: bool);
            inst fn set_fillClockwise(value: bool);
            inst fn set_fillMethod(value: crate::UnityEngine::UI::Image_FillMethod);
            inst fn set_fillOrigin(value: i32);
            virtual(33) fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_overrideSprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_pixelsPerUnitMultiplier(value: f32);
            inst fn set_preserveAspect(value: bool);
            inst fn set_sprite(value: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn set_type(value: crate::UnityEngine::UI::Image_Type);
            inst fn set_useSpriteMesh(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+FillMethod")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/FillMethod")]
    enum Image_FillMethod: i32 {
        Horizontal = 0i32,
        Radial180 = 3i32,
        Radial360 = 4i32,
        Radial90 = 2i32,
        Vertical = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+Origin180")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/Origin180")]
    enum Image_Origin180: i32 {
        Bottom = 0i32,
        Left = 1i32,
        Right = 3i32,
        Top = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+Origin360")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/Origin360")]
    enum Image_Origin360: i32 {
        Bottom = 0i32,
        Left = 3i32,
        Right = 1i32,
        Top = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+Origin90")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/Origin90")]
    enum Image_Origin90: i32 {
        BottomLeft = 0i32,
        BottomRight = 3i32,
        TopLeft = 1i32,
        TopRight = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+OriginHorizontal")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/OriginHorizontal")]
    enum Image_OriginHorizontal: i32 {
        Left = 0i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+OriginVertical")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/OriginVertical")]
    enum Image_OriginVertical: i32 {
        Bottom = 0i32,
        Top = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UI+Image+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Image/Type")]
    enum Image_Type: i32 {
        Filled = 3i32,
        Simple = 0i32,
        Sliced = 1i32,
        Tiled = 2i32,
    }
}
