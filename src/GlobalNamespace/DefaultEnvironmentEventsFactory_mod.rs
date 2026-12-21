use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DefaultEnvironmentEventsFactory")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEventsFactory", feature = "DefaultEnvironmentEventsFactory")]
    class DefaultEnvironmentEventsFactory: __il::Il2CppObject {
        methods {
            static fn InsertDefaultEvents(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
        }
    }
}
