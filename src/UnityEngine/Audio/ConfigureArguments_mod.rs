use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Audio+ConfigureArguments")]
cordl_type! {
    #[il2cpp("UnityEngine.Audio", "ConfigureArguments", feature = "UnityEngine+Audio+ConfigureArguments")]
    struct ConfigureArguments {
        fields {
            pub Now: crate::UnityEngine::AudioConfiguration,
            pub ControlContext: __il::Gc<__il::Il2CppObject>,
        }
    }
}
