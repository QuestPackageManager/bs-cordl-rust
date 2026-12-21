use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+Util+FeatureAttribute")]
cordl_type! {
    #[il2cpp("Meta.XR.Util", "FeatureAttribute", feature = "Meta+XR+Util+FeatureAttribute")]
    class FeatureAttribute: crate::System::Attribute {
        fields {
            pub _Feature_k__BackingField: crate::Meta::XR::Util::Feature,
        }
        methods {
            ctor fn New(feature: crate::Meta::XR::Util::Feature);
            inst fn _ctor(feature: crate::Meta::XR::Util::Feature) = ".ctor";
            inst fn get_Feature() -> crate::Meta::XR::Util::Feature;
        }
    }
}
