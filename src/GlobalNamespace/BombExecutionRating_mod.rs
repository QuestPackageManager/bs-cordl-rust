use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BombExecutionRating")]
cordl_type! {
    #[il2cpp("", "BombExecutionRating", feature = "BombExecutionRating")]
    class BombExecutionRating: crate::GlobalNamespace::BeatmapObjectExecutionRating, fields_at = 0x14 {
        fields {
            pub _rating_k__BackingField: crate::GlobalNamespace::BombExecutionRating_Rating,
        }
        types {
            #[cfg(feature = "BombExecutionRating+Rating")]
            pub Rating = crate::GlobalNamespace::BombExecutionRating_Rating;
        }
        methods {
            ctor fn New(_cordl_time: f32, rating: crate::GlobalNamespace::BombExecutionRating_Rating);
            inst fn _ctor(_cordl_time: f32, rating: crate::GlobalNamespace::BombExecutionRating_Rating) = ".ctor";
            inst fn get_rating() -> crate::GlobalNamespace::BombExecutionRating_Rating;
        }
    }
}
#[cfg(feature = "cordl_class_BombExecutionRating+Rating")]
cordl_type! {
    #[il2cpp("", "BombExecutionRating/Rating")]
    enum BombExecutionRating_Rating: i32 {
        NotGood = 1i32,
        OK = 0i32,
    }
}
