use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ColorUsageAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine", "ColorUsageAttribute", feature = "UnityEngine+ColorUsageAttribute")]
    class ColorUsageAttribute: crate::UnityEngine::PropertyAttribute, fields_at = 0x15 {
        fields {
            pub showAlpha: bool,
            pub hdr: bool,
            pub minBrightness: f32,
            pub maxBrightness: f32,
            pub minExposureValue: f32,
            pub maxExposureValue: f32,
        }
        methods {
            ctor fn New__cordl_bool0(showAlpha: bool);
            ctor fn New__cordl_bool1(showAlpha: bool, hdr: bool);
            inst fn _ctor__cordl_bool0(showAlpha: bool) = ".ctor";
            inst fn _ctor__cordl_bool1(showAlpha: bool, hdr: bool) = ".ctor";
        }
    }
}
