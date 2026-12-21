use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+MenuCategoryAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "MenuCategoryAttribute", feature = "UnityEngine+Timeline+MenuCategoryAttribute")]
    class MenuCategoryAttribute: crate::System::Attribute {
        fields {
            pub category: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(category: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(category: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
