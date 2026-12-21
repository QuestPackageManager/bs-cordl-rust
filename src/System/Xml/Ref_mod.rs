use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Ref")]
cordl_type! {
    #[il2cpp("System.Xml", "Ref", feature = "System+Xml+Ref")]
    class Ref: __il::Il2CppObject {
        methods {
            static fn Equal(strA: __il::Gc<__il::Il2CppString>, strB: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
