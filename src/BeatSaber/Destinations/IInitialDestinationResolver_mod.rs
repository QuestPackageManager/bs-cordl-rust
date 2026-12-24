use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+IInitialDestinationResolver")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "IInitialDestinationResolver", feature = "BeatSaber+Destinations+IInitialDestinationResolver")]
    interface IInitialDestinationResolver, contract = IInitialDestinationResolver_Methods {
        methods {
            virtual(0) fn InitializeScenesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
        }
    }
}
