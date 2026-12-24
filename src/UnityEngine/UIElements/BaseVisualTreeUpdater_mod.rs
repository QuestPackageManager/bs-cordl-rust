use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BaseVisualTreeUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BaseVisualTreeUpdater", feature = "UnityEngine+UIElements+BaseVisualTreeUpdater")]
    class BaseVisualTreeUpdater: __il::Il2CppObject, contract = BaseVisualTreeUpdater_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::UIElements::IVisualTreeUpdater,
        }
        fields {
            pub frameCount: i64,
            pub panelChanged: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>,
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            virtual(13) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            abstract(15) fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn UnityEngine_UIElements_IVisualTreeUpdater_get_FrameCount() -> i64 = "UnityEngine.UIElements.IVisualTreeUpdater.get_FrameCount";
            inst fn UnityEngine_UIElements_IVisualTreeUpdater_set_FrameCount(value: i64) = "UnityEngine.UIElements.IVisualTreeUpdater.set_FrameCount";
            abstract(14) fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_panelChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>;
            abstract(12) fn get_profilerMarker() -> crate::Unity::Profiling::ProfilerMarker;
            inst fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn remove_panelChanged(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>>>);
            inst fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
        }
    }
}
