use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EnterExceptionFilterInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EnterExceptionFilterInstruction", feature = "System+Linq+Expressions+Interpreter+EnterExceptionFilterInstruction")]
    class EnterExceptionFilterInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
