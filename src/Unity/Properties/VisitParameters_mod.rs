use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+VisitParameters")]
cordl_type! {
    #[il2cpp("Unity.Properties", "VisitParameters", feature = "Unity+Properties+VisitParameters")]
    struct VisitParameters {
        fields {
            pub _IgnoreExceptions_k__BackingField: crate::Unity::Properties::VisitExceptionKind,
        }
        methods {
            inst fn get_IgnoreExceptions() -> crate::Unity::Properties::VisitExceptionKind;
        }
    }
}
