use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+VolumeRequiresRendererFeatures")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "VolumeRequiresRendererFeatures", feature = "UnityEngine+Rendering+Universal+VolumeRequiresRendererFeatures")]
    class VolumeRequiresRendererFeatures: crate::System::Attribute {
        fields {
            pub TargetFeatureTypes: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New(featureTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor(featureTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
        }
    }
}
