use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+VisitReturnCode")]
cordl_type! {
    #[il2cpp("Unity.Properties", "VisitReturnCode")]
    enum VisitReturnCode: i32 {
        _cordl_Ok = 0i32 => "Ok",
        NullContainer = 1i32,
        InvalidContainerType = 2i32,
        MissingPropertyBag = 3i32,
        InvalidPath = 4i32,
        InvalidCast = 5i32,
        AccessViolation = 6i32,
    }
}
