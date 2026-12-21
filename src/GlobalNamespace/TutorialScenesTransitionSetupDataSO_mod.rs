use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "TutorialScenesTransitionSetupDataSO", feature = "TutorialScenesTransitionSetupDataSO")]
    class TutorialScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>, crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType>>,
        }
        types {
            #[cfg(feature = "TutorialScenesTransitionSetupDataSO+TutorialEndStateType")]
            pub TutorialEndStateType = crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType;
        }
        methods {
            inst fn Finish(endState: crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType);
            inst fn Init(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, environmentsListModel: __il::Gc<crate::GlobalNamespace::EnvironmentsListModel>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>, crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO>, crate::GlobalNamespace::TutorialScenesTransitionSetupDataSO_TutorialEndStateType>>);
        }
    }
}
#[cfg(feature = "cordl_class_TutorialScenesTransitionSetupDataSO+TutorialEndStateType")]
cordl_type! {
    #[il2cpp("", "TutorialScenesTransitionSetupDataSO/TutorialEndStateType")]
    enum TutorialScenesTransitionSetupDataSO_TutorialEndStateType: i32 {
        Completed = 0i32,
        Restart = 2i32,
        ReturnToMenu = 1i32,
    }
}
