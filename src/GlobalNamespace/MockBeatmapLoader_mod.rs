use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapLoader")]
cordl_type! {
    #[il2cpp("", "MockBeatmapLoader", feature = "MockBeatmapLoader")]
    class MockBeatmapLoader: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMockBeatmapDataProvider,
            crate::System::IDisposable,
        }
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
        }
        methods {
            inst fn Dispose();
            inst fn GetBeatmapData(beatmap: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MockBeatmapData>>>;
            ctor fn New(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>);
            inst fn _ctor(beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>) = ".ctor";
        }
    }
}
