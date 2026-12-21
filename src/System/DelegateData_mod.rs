use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DelegateData")]
cordl_type! {
    #[il2cpp("System", "DelegateData", feature = "System+DelegateData")]
    class DelegateData: __il::Il2CppObject {
        fields {
            pub target_type: __il::Gc<crate::System::Type>,
            pub method_name: __il::Gc<__il::Il2CppString>,
            pub curried_first_arg: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
