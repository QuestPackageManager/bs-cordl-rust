use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataCallbackWrapper_1")]
cordl_type! {
    #[il2cpp("", "BeatmapDataCallbackWrapper`1", feature = "BeatmapDataCallbackWrapper_1")]
    class BeatmapDataCallbackWrapper_1<T>: crate::GlobalNamespace::BeatmapDataCallbackWrapper {
        fields {
            pub _callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>,
        }
        methods {
            virtual(4) fn CallCallback(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>);
            ctor fn New(callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>, aheadTime: f32, beatmapEventSubtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn _ctor(callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>, aheadTime: f32, beatmapEventSubtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
        }
    }
}
