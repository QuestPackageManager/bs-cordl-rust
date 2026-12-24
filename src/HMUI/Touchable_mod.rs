use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+Touchable")]
cordl_type! {
    #[il2cpp("HMUI", "Touchable", feature = "HMUI+Touchable")]
    class Touchable: crate::UnityEngine::UI::Graphic, fields_at = 0xa4, marker = UnityObject {
        fields {
            pub _skew: f32,
        }
        methods {
            ctor fn New();
            virtual(44) fn OnPopulateMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            inst fn _ctor() = ".ctor";
            inst fn get_skew() -> f32;
        }
    }
}
