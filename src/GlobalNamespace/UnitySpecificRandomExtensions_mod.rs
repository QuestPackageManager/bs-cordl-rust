use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnitySpecificRandomExtensions")]
cordl_type! {
    #[il2cpp("", "UnitySpecificRandomExtensions", feature = "UnitySpecificRandomExtensions")]
    class UnitySpecificRandomExtensions: __il::Il2CppObject {
        methods {
            static fn InsideUnitSphere(random: __il::Gc<crate::GlobalNamespace::IRandom>) -> crate::UnityEngine::Vector3;
            static fn OnUnitSphere(random: __il::Gc<crate::GlobalNamespace::IRandom>) -> crate::UnityEngine::Vector3;
        }
    }
}
