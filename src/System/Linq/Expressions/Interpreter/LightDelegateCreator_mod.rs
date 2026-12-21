use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LightDelegateCreator")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LightDelegateCreator", feature = "System+Linq+Expressions+Interpreter+LightDelegateCreator")]
    class LightDelegateCreator: __il::Il2CppObject {
        fields {
            pub _lambda: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>,
            pub _Interpreter_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>,
        }
        methods {
            inst fn CreateDelegate_0() -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            inst fn CreateDelegate_Il2CppArray1(closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>) -> __il::Gc<crate::System::Delegate> = "CreateDelegate";
            ctor fn New(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>, lambda: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>);
            inst fn _ctor(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>, lambda: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) = ".ctor";
            inst fn get_Interpreter() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>;
        }
    }
}
