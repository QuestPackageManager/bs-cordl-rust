use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Permissions+SecurityAction")]
cordl_type! {
    #[il2cpp("System.Security.Permissions", "SecurityAction")]
    enum SecurityAction: i32 {
        Demand = 2i32,
        _cordl_Assert = 3i32 => "Assert",
        Deny = 4i32,
        PermitOnly = 5i32,
        LinkDemand = 6i32,
        InheritanceDemand = 7i32,
        RequestMinimum = 8i32,
        RequestOptional = 9i32,
        RequestRefuse = 10i32,
    }
}
