use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+EmptyBoxGraphic")]
cordl_type! {
    #[il2cpp("HMUI", "EmptyBoxGraphic", feature = "HMUI+EmptyBoxGraphic")]
    class EmptyBoxGraphic: crate::UnityEngine::UI::Graphic, fields_at = 0xa4, marker = UnityObject {
        fields {
            pub _depth: f32,
        }
        methods {
            ctor fn New();
            inst fn OnDrawGizmosSelected();
            virtual(44) fn OnPopulateMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn _ctor() = ".ctor";
        }
    }
}
