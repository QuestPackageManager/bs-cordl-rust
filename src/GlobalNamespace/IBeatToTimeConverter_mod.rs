use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatToTimeConverter")]
cordl_type! {
    #[il2cpp("", "IBeatToTimeConverter", feature = "IBeatToTimeConverter")]
    interface IBeatToTimeConverter, contract = IBeatToTimeConverter_Methods {
        methods {
            virtual(0) fn ConvertBeatToTime(beat: f32) -> f32;
        }
    }
}
