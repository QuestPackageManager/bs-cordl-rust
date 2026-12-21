use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ParameterAttributes")]
cordl_type! {
    #[il2cpp("System.Reflection", "ParameterAttributes")]
    enum ParameterAttributes: i32 {
        HasDefault = 4096i32,
        HasFieldMarshal = 8192i32,
        In = 1i32,
        Lcid = 4i32,
        None = 0i32,
        Optional = 16i32,
        Out = 2i32,
        Reserved3 = 16384i32,
        Reserved4 = 32768i32,
        ReservedMask = 61440i32,
        Retval = 8i32,
    }
}
