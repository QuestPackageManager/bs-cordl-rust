use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBeatmapEventDataProcessor")]
cordl_type! {
    #[il2cpp("", "FloatFxBeatmapEventDataProcessor", feature = "FloatFxBeatmapEventDataProcessor")]
    class FloatFxBeatmapEventDataProcessor: crate::GlobalNamespace::FloatFxBeatmapEventDataProcessor_1<__il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>> {
        methods {
            ctor fn New();
            virtual(8) fn UpdateByOther(current: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>, other: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            inst fn _ctor() = ".ctor";
        }
    }
}
