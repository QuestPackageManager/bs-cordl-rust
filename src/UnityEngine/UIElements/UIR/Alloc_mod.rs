use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+Alloc")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "Alloc", feature = "UnityEngine+UIElements+UIR+Alloc")]
    struct Alloc {
        fields {
            pub start: u32,
            pub _cordl_size: u32,
            pub handle: __il::Gc<__il::Il2CppObject>,
            pub shortLived: bool,
        }
    }
}
