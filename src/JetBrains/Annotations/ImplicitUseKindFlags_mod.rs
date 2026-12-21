use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ImplicitUseKindFlags")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ImplicitUseKindFlags")]
    enum ImplicitUseKindFlags: i32 {
        Access = 1i32,
        Assign = 2i32,
        Default = 7i32,
        InstantiatedNoFixedConstructorSignature = 8i32,
        InstantiatedWithFixedConstructorSignature = 4i32,
    }
}
