use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+ResourceProviders+ProviderBehaviourFlags"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.ResourceProviders", "ProviderBehaviourFlags")]
    enum ProviderBehaviourFlags: i32 {
        CanProvideWithFailedDependencies = 1i32,
        None = 0i32,
    }
}
