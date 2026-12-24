use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CurvedCanvasSettings")]
cordl_type! {
    #[il2cpp("HMUI", "CurvedCanvasSettings", feature = "HMUI+CurvedCanvasSettings")]
    class CurvedCanvasSettings: crate::UnityEngine::UI::Graphic, fields_at = 0xa4, marker = UnityObject {
        fields {
            pub _radius: f32,
            pub _useFlatInEditMode: bool,
        }
        consts {
            kMaxElementWidth: f32 = 10f32;
        }
        methods {
            ctor fn New();
            virtual(44) fn OnPopulateMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            static fn RebuildAndSetup(t: __il::Gc<crate::UnityEngine::Transform>);
            inst fn SetRadius(value: f32);
            virtual(6) fn Start();
            inst fn TransformPointFromCanvasTo3D(point: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector3;
            inst fn _ctor() = ".ctor";
            inst fn get_radius() -> f32;
        }
    }
}
