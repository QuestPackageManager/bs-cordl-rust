use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IVisualTreeUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IVisualTreeUpdater", feature = "UnityEngine+UIElements+IVisualTreeUpdater")]
    interface IVisualTreeUpdater, contract = IVisualTreeUpdater_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(5) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            virtual(4) fn Update();
            virtual(0) fn get_FrameCount() -> i64;
            virtual(3) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            virtual(1) fn set_FrameCount(value: i64);
            virtual(2) fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
        }
    }
}
