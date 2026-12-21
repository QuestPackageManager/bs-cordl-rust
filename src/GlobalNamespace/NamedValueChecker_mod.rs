use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedValueChecker")]
cordl_type! {
    #[il2cpp("", "NamedValueChecker", feature = "NamedValueChecker")]
    class NamedValueChecker: __il::Il2CppObject {
        methods {
            static fn Check(fieldName: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, expectedValue: __il::Gc<__il::Il2CppObject>, assertMessageSb: __il::Gc<crate::System::Text::StringBuilder>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
