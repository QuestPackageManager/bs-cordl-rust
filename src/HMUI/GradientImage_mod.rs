use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+GradientImage")]
cordl_type! {
    #[il2cpp("HMUI", "GradientImage", feature = "HMUI+GradientImage")]
    class GradientImage: crate::UnityEngine::UI::Image, marker = UnityObject {
        fields {
            pub _color0: crate::UnityEngine::Color,
            pub _color1: crate::UnityEngine::Color,
            pub _curvedCanvasSettingsHelper: __il::Gc<crate::HMUI::CurvedCanvasSettingsHelper>,
        }
        methods {
            static fn AddQuad_Il2CppArray_Color32_Il2CppArray0(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, quadPositions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, color: crate::UnityEngine::Color32, quadUVs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>) = "AddQuad";
            static fn AddQuad_Vector2_Vector2_Color32_Color32_Vector2_Vector2_f32_f32_2(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color0: crate::UnityEngine::Color32, color1: crate::UnityEngine::Color32, uv0Min: crate::UnityEngine::Vector2, uv0Max: crate::UnityEngine::Vector2, elementWidthScale: f32, curvedUIRadius: f32) = "AddQuad";
            static fn AddQuad_Vector2_Vector2_Color32_Vector2_Vector2_1(vertexHelper: __il::Gc<crate::UnityEngine::UI::VertexHelper>, posMin: crate::UnityEngine::Vector2, posMax: crate::UnityEngine::Vector2, color: crate::UnityEngine::Color32, uvMin: crate::UnityEngine::Vector2, uvMax: crate::UnityEngine::Vector2) = "AddQuad";
            inst fn GenerateFilledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>, preserveAspect: bool);
            inst fn GenerateSimpleSprite(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>, lPreserveAspect: bool, curvedUIRadius: f32);
            inst fn GenerateSlicedSprite(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>, curvedUIRadius: f32);
            inst fn GenerateTiledSprite(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn GetAdjustedBorders(border: crate::UnityEngine::Vector4, rect: crate::UnityEngine::Rect) -> crate::UnityEngine::Vector4;
            inst fn GetDrawingDimensions(shouldPreserveAspect: bool) -> crate::UnityEngine::Vector4;
            ctor fn New();
            virtual(44) fn OnPopulateMesh(toFill: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            static fn RadialCut_Il2CppArray0(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, uv: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, fill: f32, invert: bool, corner: i32) -> bool = "RadialCut";
            static fn RadialCut_f32_1(xy: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, cos: f32, sin: f32, invert: bool, corner: i32) = "RadialCut";
            inst fn _ctor() = ".ctor";
            inst fn get_color0() -> crate::UnityEngine::Color;
            inst fn get_color1() -> crate::UnityEngine::Color;
            inst fn set_color0(value: crate::UnityEngine::Color);
            inst fn set_color1(value: crate::UnityEngine::Color);
        }
    }
}
