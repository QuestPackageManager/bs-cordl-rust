use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ExceptionHelpers")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ExceptionHelpers", feature = "System+Linq+Expressions+Interpreter+ExceptionHelpers")]
    class ExceptionHelpers: __il::Il2CppObject {
        methods {
            static fn UnwrapAndRethrow(exception: __il::Gc<crate::System::Reflection::TargetInvocationException>);
        }
    }
}
