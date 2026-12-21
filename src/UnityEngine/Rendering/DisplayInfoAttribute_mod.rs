use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DisplayInfoAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DisplayInfoAttribute", feature = "UnityEngine+Rendering+DisplayInfoAttribute")]
    class DisplayInfoAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub order: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
