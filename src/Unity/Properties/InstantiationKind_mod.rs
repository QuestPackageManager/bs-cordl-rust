use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+InstantiationKind")]
cordl_type! {
    #[il2cpp("Unity.Properties", "InstantiationKind")]
    enum InstantiationKind: i32 {
        Activator = 0i32,
        NotInstantiatable = 2i32,
        PropertyBagOverride = 1i32,
    }
}
