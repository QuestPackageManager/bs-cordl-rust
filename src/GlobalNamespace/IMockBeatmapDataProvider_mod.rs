use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMockBeatmapDataProvider")]
cordl_type! {
    #[il2cpp("", "IMockBeatmapDataProvider", feature = "IMockBeatmapDataProvider")]
    interface IMockBeatmapDataProvider, contract = IMockBeatmapDataProvider_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn GetBeatmapData(beatmap: __il::Gc<crate::GlobalNamespace::BeatmapKeyNetSerializable>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::MockBeatmapData>>>;
        }
    }
}
