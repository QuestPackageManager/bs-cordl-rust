use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+InitialDestinationController")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "InitialDestinationController", feature = "BeatSaber+Destinations+InitialDestinationController")]
    class InitialDestinationController: __il::Il2CppObject {
        fields {
            pub _initialDestinationOverride: __il::Gc<crate::BeatSaber::Destinations::Destination>,
            pub _initialDestinationResolver: __il::Gc<crate::BeatSaber::Destinations::IInitialDestinationResolver>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _currentState_k__BackingField: crate::BeatSaber::Destinations::InitialDestinationController_State,
        }
        consts {
            kDefaultInitialDestinationFlags: crate::BeatSaber::Destinations::DestinationFlags = <crate::BeatSaber::Destinations::DestinationFlags>::RequiresHealthWarning;
        }
        types {
            #[cfg(feature = "BeatSaber+Destinations+InitialDestinationController+State")]
            pub State = crate::BeatSaber::Destinations::InitialDestinationController_State;
        }
        methods {
            inst fn InitializeInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeScenesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn Reset();
            inst fn SetDestinationResolver(initialDestinationResolver: __il::Gc<crate::BeatSaber::Destinations::IInitialDestinationResolver>);
            inst fn SetTargetDestination(targetDestination: __il::Gc<crate::BeatSaber::Destinations::Destination>);
            inst fn _ctor() = ".ctor";
            inst fn get_currentState() -> crate::BeatSaber::Destinations::InitialDestinationController_State;
            inst fn get_hasCustomDestination() -> bool;
            inst fn get_initialDestination() -> __il::Gc<crate::BeatSaber::Destinations::Destination>;
            inst fn set_currentState(value: crate::BeatSaber::Destinations::InitialDestinationController_State);
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Destinations+InitialDestinationController+State")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "InitialDestinationController/State")]
    enum InitialDestinationController_State: i32 {
        NotInitialized = 0i32,
        Initializing = 1i32,
        FinishedInitialization = 2i32,
    }
}
