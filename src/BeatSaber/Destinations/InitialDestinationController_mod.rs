use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+InitialDestinationController")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "InitialDestinationController", feature = "BeatSaber+Destinations+InitialDestinationController")]
    class InitialDestinationController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _initialDestinationOverride: __il::Gc<crate::BeatSaber::Destinations::Destination>,
            pub _initialDestinationOverrideSource: crate::BeatSaber::Destinations::DestinationSource,
            pub _initialDestinationResolver: __il::Gc<crate::BeatSaber::Destinations::IInitialDestinationResolver>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
        }
        methods {
            static fn GetDestinationSourcePriority(destinationSource: crate::BeatSaber::Destinations::DestinationSource) -> i32;
            inst fn InitializeInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeScenesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OverrideDestination(destinationSource: crate::BeatSaber::Destinations::DestinationSource, destination: __il::Gc<crate::BeatSaber::Destinations::Destination>);
            inst fn Reset();
            inst fn SetDestinationResolver(initialDestinationResolver: __il::Gc<crate::BeatSaber::Destinations::IInitialDestinationResolver>);
            inst fn _ctor() = ".ctor";
            inst fn get_initialDestination() -> __il::Gc<crate::BeatSaber::Destinations::Destination>;
        }
    }
}
