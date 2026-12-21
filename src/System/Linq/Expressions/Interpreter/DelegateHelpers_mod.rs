use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DelegateHelpers")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DelegateHelpers", feature = "System+Linq+Expressions+Interpreter+DelegateHelpers")]
    class DelegateHelpers: __il::Il2CppObject {
        methods {
            static fn MakeDelegate(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Type>;
        }
    }
}
