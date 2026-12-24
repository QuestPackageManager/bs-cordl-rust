use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataCallbackWrapper")]
cordl_type! {
    #[il2cpp("", "BeatmapDataCallbackWrapper", feature = "BeatmapDataCallbackWrapper")]
    class BeatmapDataCallbackWrapper: __il::Il2CppObject, contract = BeatmapDataCallbackWrapper_Methods {
        fields {
            pub BasicBeatmapEventType: __il::Gc<crate::System::Type>,
            pub basicBeatmapEventTypeId: i32,
            pub aheadTime: f32,
            pub subtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            abstract(4) fn CallCallback(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>);
            ctor fn New(aheadTime: f32, BasicBeatmapEventType: __il::Gc<crate::System::Type>, subtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor(aheadTime: f32, BasicBeatmapEventType: __il::Gc<crate::System::Type>, subtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
        }
    }
}
