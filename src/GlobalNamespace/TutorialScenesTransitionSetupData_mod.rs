use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TutorialScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "TutorialScenesTransitionSetupData", feature = "TutorialScenesTransitionSetupData")]
    class TutorialScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        fields {
            pub didFinishEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>, crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType>>,
        }
        types {
            #[cfg(feature = "TutorialScenesTransitionSetupData+TutorialEndStateType")]
            pub TutorialEndStateType = crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType;
        }
        methods {
            inst fn Finish(endState: crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType);
            inst fn Init(playerSpecificSettings: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, gameplayAdditionalInformation: __il::Gc<crate::GlobalNamespace::GameplayAdditionalInformation>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>, crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType>>);
            inst fn remove_didFinishEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::TutorialScenesTransitionSetupData>, crate::GlobalNamespace::TutorialScenesTransitionSetupData_TutorialEndStateType>>);
        }
    }
}
#[cfg(feature = "cordl_class_TutorialScenesTransitionSetupData+TutorialEndStateType")]
cordl_type! {
    #[il2cpp("", "TutorialScenesTransitionSetupData/TutorialEndStateType")]
    enum TutorialScenesTransitionSetupData_TutorialEndStateType: i32 {
        Completed = 0i32,
        Restart = 2i32,
        ReturnToMenu = 1i32,
    }
}
