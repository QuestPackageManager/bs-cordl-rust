use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SFB+ExtensionFilter")]
cordl_type! {
    #[il2cpp("SFB", "ExtensionFilter", feature = "SFB+ExtensionFilter")]
    struct ExtensionFilter {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _extensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn _ctor(filterName: __il::Gc<__il::Il2CppString>, filterExtensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
