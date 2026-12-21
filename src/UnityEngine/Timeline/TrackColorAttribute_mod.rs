use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TrackColorAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TrackColorAttribute", feature = "UnityEngine+Timeline+TrackColorAttribute")]
    class TrackColorAttribute: crate::System::Attribute {
        fields {
            pub m_Color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New(r: f32, g: f32, b: f32);
            inst fn _ctor(r: f32, g: f32, b: f32) = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
        }
    }
}
