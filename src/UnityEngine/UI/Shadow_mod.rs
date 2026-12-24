use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Shadow")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Shadow", feature = "UnityEngine+UI+Shadow")]
    class Shadow: crate::UnityEngine::UI::BaseMeshEffect, marker = UnityObject {
        fields {
            pub m_EffectColor: crate::UnityEngine::Color,
            pub m_EffectDistance: crate::UnityEngine::Vector2,
            pub m_UseGraphicAlpha: bool,
        }
        consts {
            kMaxEffectDistance: f32 = 600f32;
        }
        methods {
            inst fn ApplyShadow(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, color: crate::UnityEngine::Color32, start: i32, end: i32, x: f32, y: f32);
            inst fn ApplyShadowZeroAlloc(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, color: crate::UnityEngine::Color32, start: i32, end: i32, x: f32, y: f32);
            virtual(20) fn ModifyMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_effectColor() -> crate::UnityEngine::Color;
            inst fn get_effectDistance() -> crate::UnityEngine::Vector2;
            inst fn get_useGraphicAlpha() -> bool;
            inst fn set_effectColor(value: crate::UnityEngine::Color);
            inst fn set_effectDistance(value: crate::UnityEngine::Vector2);
            inst fn set_useGraphicAlpha(value: bool);
        }
    }
}
