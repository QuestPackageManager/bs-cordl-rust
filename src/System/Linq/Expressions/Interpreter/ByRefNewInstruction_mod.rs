use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ByRefNewInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ByRefNewInstruction", feature = "System+Linq+Expressions+Interpreter+ByRefNewInstruction")]
    class ByRefNewInstruction: crate::System::Linq::Expressions::Interpreter::NewInstruction {
        fields {
            pub _byrefArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>>>,
        }
        methods {
            ctor fn New(target: __il::Gc<crate::System::Reflection::ConstructorInfo>, argumentCount: i32, byrefArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>>>);
            inst fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(target: __il::Gc<crate::System::Reflection::ConstructorInfo>, argumentCount: i32, byrefArgs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ByRefUpdater>>>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
