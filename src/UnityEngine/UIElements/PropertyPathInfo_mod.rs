use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PropertyPathInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PropertyPathInfo", feature = "UnityEngine+UIElements+PropertyPathInfo")]
    struct PropertyPathInfo {
        fields {
            pub propertyPath: crate::Unity::Properties::PropertyPath,
            pub _cordl_type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn _ctor(propertyPath: __il::ByRef<crate::Unity::Properties::PropertyPath>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
