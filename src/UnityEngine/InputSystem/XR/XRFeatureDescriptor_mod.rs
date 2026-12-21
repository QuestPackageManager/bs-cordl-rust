use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+XRFeatureDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "XRFeatureDescriptor", feature = "UnityEngine+InputSystem+XR+XRFeatureDescriptor")]
    struct XRFeatureDescriptor {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub usageHints: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::XR::UsageHint>>,
            pub featureType: crate::UnityEngine::InputSystem::XR::FeatureType,
            pub customSize: u32,
        }
    }
}
