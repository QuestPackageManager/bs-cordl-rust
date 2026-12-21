use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeUpdater")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeUpdater", feature = "UnityEngine+UIElements+VisualTreeUpdater")]
    class VisualTreeUpdater: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub m_UpdaterArray: __il::Gc<crate::UnityEngine::UIElements::VisualTreeUpdater_UpdaterArray>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeUpdater+UpdaterArray")]
            pub UpdaterArray = crate::UnityEngine::UIElements::VisualTreeUpdater_UpdaterArray;
        }
        methods {
            inst fn Dispose();
            inst fn GetUpdater(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>;
            ctor fn New(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn OnVersionChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, versionChangeType: crate::UnityEngine::UIElements::VersionChangeType);
            inst fn SetDefaultUpdaters();
            inst fn SetUpdater_IVisualTreeUpdater_VisualTreeUpdatePhase0(updater: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>, phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) = "SetUpdater";
            inst fn SetUpdater_VisualTreeUpdatePhase1<T>(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) = "SetUpdater";
            inst fn UpdateVisualTreePhase(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase);
            inst fn _ctor(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeUpdater+UpdaterArray")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeUpdater/UpdaterArray", feature = "UnityEngine+UIElements+VisualTreeUpdater+UpdaterArray")]
    class VisualTreeUpdater_UpdaterArray: __il::Il2CppObject {
        fields {
            pub m_VisualTreeUpdaters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item_VisualTreeUpdatePhase0(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater> = "get_Item";
            inst fn get_Item_i32_1(index: i32) -> __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater> = "get_Item";
            inst fn set_Item(phase: crate::UnityEngine::UIElements::VisualTreeUpdatePhase, value: __il::Gc<crate::UnityEngine::UIElements::IVisualTreeUpdater>);
        }
    }
}
