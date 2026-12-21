use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MonoListItem")]
cordl_type! {
    #[il2cpp("System", "MonoListItem", feature = "System+MonoListItem")]
    class MonoListItem: __il::Il2CppObject {
        fields {
            pub next: __il::Gc<crate::System::MonoListItem>,
            pub data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
