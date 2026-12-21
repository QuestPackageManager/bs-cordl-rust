use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EnterFaultInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EnterFaultInstruction", feature = "System+Linq+Expressions+Interpreter+EnterFaultInstruction")]
    class EnterFaultInstruction: crate::System::Linq::Expressions::Interpreter::IndexedBranchInstruction {
        methods {
            static fn Create(labelIndex: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::EnterFaultInstruction>;
            ctor fn New(labelIndex: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(labelIndex: i32) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
