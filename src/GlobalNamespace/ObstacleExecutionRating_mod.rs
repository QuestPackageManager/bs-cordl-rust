use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleExecutionRating")]
cordl_type! {
    #[il2cpp("", "ObstacleExecutionRating", feature = "ObstacleExecutionRating")]
    class ObstacleExecutionRating: crate::GlobalNamespace::BeatmapObjectExecutionRating, fields_at = 0x14 {
        fields {
            pub _rating_k__BackingField: crate::GlobalNamespace::ObstacleExecutionRating_Rating,
        }
        types {
            #[cfg(feature = "ObstacleExecutionRating+Rating")]
            pub Rating = crate::GlobalNamespace::ObstacleExecutionRating_Rating;
        }
        methods {
            ctor fn New(_cordl_time: f32, rating: crate::GlobalNamespace::ObstacleExecutionRating_Rating);
            inst fn _ctor(_cordl_time: f32, rating: crate::GlobalNamespace::ObstacleExecutionRating_Rating) = ".ctor";
            inst fn get_rating() -> crate::GlobalNamespace::ObstacleExecutionRating_Rating;
        }
    }
}
#[cfg(feature = "cordl_class_ObstacleExecutionRating+Rating")]
cordl_type! {
    #[il2cpp("", "ObstacleExecutionRating/Rating")]
    enum ObstacleExecutionRating_Rating: i32 {
        NotGood = 1i32,
        OK = 0i32,
    }
}
