use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AssignLocalToClosureInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AssignLocalToClosureInstruction", feature = "System+Linq+Expressions+Interpreter+AssignLocalToClosureInstruction")]
    class AssignLocalToClosureInstruction: crate::System::Linq::Expressions::Interpreter::LocalAccessInstruction {
        methods {
            ctor fn New(index: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(index: i32) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
