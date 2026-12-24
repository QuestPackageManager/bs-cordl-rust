use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+InitialDestinationException")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "InitialDestinationException", feature = "BeatSaber+Destinations+InitialDestinationException")]
    class InitialDestinationException: crate::System::Exception, contract = InitialDestinationException_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
