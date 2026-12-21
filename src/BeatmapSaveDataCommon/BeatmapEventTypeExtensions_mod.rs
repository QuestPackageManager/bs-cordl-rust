use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+BeatmapEventTypeExtensions")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "BeatmapEventTypeExtensions", feature = "BeatmapSaveDataCommon+BeatmapEventTypeExtensions")]
    class BeatmapEventTypeExtensions: __il::Il2CppObject {
        methods {
            static fn GetSpecialEventTypes() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::BeatmapSaveDataCommon::BeatmapEventType>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
