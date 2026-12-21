use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+BSClientProviderInitializationState")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "BSClientProviderInitializationState")]
    enum BSClientProviderInitializationState: i32 {
        FailedToInitialize = 3i32,
        Initialized = 2i32,
        Initializing = 1i32,
        NotInitialized = 0i32,
    }
}
