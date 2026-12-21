use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+VisitExceptionKind")]
cordl_type! {
    #[il2cpp("Unity.Properties", "VisitExceptionKind")]
    enum VisitExceptionKind: i32 {
        All = 3i32,
        Internal = 1i32,
        None = 0i32,
        Visitor = 2i32,
    }
}
