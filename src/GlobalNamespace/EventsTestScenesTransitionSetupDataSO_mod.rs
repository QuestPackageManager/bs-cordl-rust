use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EventsTestScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "EventsTestScenesTransitionSetupDataSO", feature = "EventsTestScenesTransitionSetupDataSO")]
    class EventsTestScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            inst fn Init(environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
