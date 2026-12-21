use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+RuntimeVariables")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RuntimeVariables", feature = "System+Linq+Expressions+Interpreter+RuntimeVariables")]
    class RuntimeVariables: __il::Il2CppObject {
        implements {
            crate::System::Runtime::CompilerServices::IRuntimeVariables,
        }
        fields {
            pub _boxes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>,
        }
        methods {
            static fn Create(boxes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>) -> __il::Gc<crate::System::Runtime::CompilerServices::IRuntimeVariables>;
            ctor fn New(boxes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>);
            inst fn _ctor(boxes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>) = ".ctor";
        }
    }
}
