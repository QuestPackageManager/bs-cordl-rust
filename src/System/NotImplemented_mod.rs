use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+NotImplemented")]
cordl_type! {
    #[il2cpp("System", "NotImplemented", feature = "System+NotImplemented")]
    class NotImplemented: __il::Il2CppObject {
        methods {
            static fn get_ByDesign() -> __il::Gc<crate::System::Exception>;
        }
    }
}
