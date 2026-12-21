use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+EventAttributes")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "EventAttributes", feature = "UnityEngine+VFX+EventAttributes")]
    struct EventAttributes {
        fields {
            pub content: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::VFX::EventAttribute>>>,
        }
    }
}
