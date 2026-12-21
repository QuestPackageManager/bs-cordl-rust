use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+AppRestartRequestedException")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "AppRestartRequestedException", feature = "BeatSaber+Destinations+AppRestartRequestedException")]
    class AppRestartRequestedException: crate::BeatSaber::Destinations::InitialDestinationException {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
