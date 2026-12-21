use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+AppQuitRequestedException")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "AppQuitRequestedException", feature = "BeatSaber+Destinations+AppQuitRequestedException")]
    class AppQuitRequestedException: crate::BeatSaber::Destinations::InitialDestinationException {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
