use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorBoostBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "ColorBoostBeatmapEventData", feature = "ColorBoostBeatmapEventData")]
    class ColorBoostBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub boostColorsAreOn: bool,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, boostColorsAreOn: bool);
            inst fn _ctor(_cordl_time: f32, boostColorsAreOn: bool) = ".ctor";
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::ColorBoostBeatmapEventData>;
        }
    }
}
