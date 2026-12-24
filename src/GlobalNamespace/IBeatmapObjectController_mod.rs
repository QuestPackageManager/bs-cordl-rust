use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapObjectController")]
cordl_type! {
    #[il2cpp("", "IBeatmapObjectController", feature = "IBeatmapObjectController")]
    interface IBeatmapObjectController, contract = IBeatmapObjectController_Methods {
        methods {
            virtual(0) fn Dissolve(duration: f32);
            virtual(2) fn Hide(hide: bool);
            virtual(1) fn Pause(pause: bool);
        }
    }
}
