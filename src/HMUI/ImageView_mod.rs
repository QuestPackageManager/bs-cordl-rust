use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ImageView")]
cordl_type! {
    #[il2cpp("HMUI", "ImageView", feature = "HMUI+ImageView")]
    class ImageView: crate::HMUI::ImageViewBase, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IComponentRefresher,
        }
        fields {
            pub _useScriptableObjectColors: bool,
            pub _colorSo: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _color0So: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _color1So: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _skew: f32,
            pub _gradient: bool,
            pub _color0: crate::UnityEngine::Color,
            pub _color1: crate::UnityEngine::Color,
            pub _gradientDirection: crate::HMUI::ImageView_GradientDirection,
            pub _flipGradientColors: bool,
            pub _curvedCanvasSettingsHelper: __il::Gc<crate::HMUI::CurvedCanvasSettingsHelper>,
        }
        types {
            #[cfg(feature = "HMUI+ImageView+GradientDirection")]
            pub GradientDirection = crate::HMUI::ImageView_GradientDirection;
        }
        methods {
            static fn AddQuadWithHorizontalGradient(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color0: crate::UnityEngine::Color32, color1: crate::UnityEngine::Color32, uv0Min: crate::UnityEngine::Vector2, uv0Max: crate::UnityEngine::Vector2, uv1Min: crate::UnityEngine::Vector2, uv1Max: crate::UnityEngine::Vector2, elementWidthScale: f32, curvedUIRadius: f32, skewFactor: f32, skewOffset: f32);
            static fn AddQuadWithVerticalGradient(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color0: crate::UnityEngine::Color32, color1: crate::UnityEngine::Color32, uv0Min: crate::UnityEngine::Vector2, uv0Max: crate::UnityEngine::Vector2, uv1Min: crate::UnityEngine::Vector2, uv1Max: crate::UnityEngine::Vector2, elementWidthScale: f32, curvedUIRadius: f32, skewFactor: f32, skewOffset: f32);
            static fn AddQuad_Il2CppArray_Color32_Il2CppArray0(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, quadPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, color: crate::UnityEngine::Color32, quadUVs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>) = "AddQuad";
            static fn AddQuad_Vector2_Vector2_Color32_Vector2_Vector2_Vector2_Vector2_f32_f32_f32_f32_2(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color: crate::UnityEngine::Color32, uv0Min: crate::UnityEngine::Vector2, uv0Max: crate::UnityEngine::Vector2, uv1Min: crate::UnityEngine::Vector2, uv1Max: crate::UnityEngine::Vector2, elementWidthScale: f32, curvedUIRadius: f32, skewFactor: f32, skewOffset: f32) = "AddQuad";
            static fn AddQuad_Vector2_Vector2_Color32_Vector2_Vector2_f32_f32_1(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color: crate::UnityEngine::Color32, uvMin: crate::UnityEngine::Vector2, uvMax: crate::UnityEngine::Vector2, elementWidthScale: f32, curvedUIRadius: f32) = "AddQuad";
            inst fn GenerateFilledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>, preserveAspect: bool, curvedUIRadius: f32);
            inst fn GenerateSimpleSprite(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>, lPreserveAspect: bool, curvedUIRadius: f32);
            inst fn GenerateSlicedSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>, curvedUIRadius: f32);
            inst fn GenerateTiledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>, curvedUIRadius: f32);
            static fn GetAdjustedBorders(border: crate::UnityEngine::Vector4, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector4;
            inst fn GetDrawingDimensions(shouldPreserveAspect: bool) -> crate::UnityEngine::Vector4;
            static fn GetNumberOfElements(curvedUIRadius: f32, width: f32) -> i32;
            ctor fn New();
            virtual(5) fn OnEnable();
            virtual(44) fn OnPopulateMesh(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            static fn RadialCut_Il2CppArray0(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, uv: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, fill: f32, invert: bool, corner: i32) -> bool = "RadialCut";
            static fn RadialCut_f32_1(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, cos: f32, sin: f32, invert: bool, corner: i32) = "RadialCut";
            inst fn __Refresh();
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_color() -> crate::UnityEngine::Color;
            virtual(91) fn get_color0() -> crate::UnityEngine::Color;
            virtual(93) fn get_color1() -> crate::UnityEngine::Color;
            virtual(89) fn get_gradient() -> bool;
            inst fn get_skew() -> f32;
            inst fn get_useScriptableObjectColors() -> bool;
            virtual(23) fn set_color(value: crate::UnityEngine::Color);
            virtual(92) fn set_color0(value: crate::UnityEngine::Color);
            virtual(94) fn set_color1(value: crate::UnityEngine::Color);
            virtual(90) fn set_gradient(value: bool);
            inst fn set_useScriptableObjectColors(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+ImageView+GradientDirection")]
cordl_type! {
    #[il2cpp("HMUI", "ImageView/GradientDirection")]
    enum ImageView_GradientDirection: i32 {
        Horizontal = 0i32,
        Vertical = 1i32,
    }
}
