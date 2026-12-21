use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LeaveExceptionHandlerInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LeaveExceptionHandlerInstruction", feature = "System+Linq+Expressions+Interpreter+LeaveExceptionHandlerInstruction")]
    class LeaveExceptionHandlerInstruction: crate::System::Linq::Expressions::Interpreter::IndexedBranchInstruction, fields_at = 0x14 {
        fields {
            pub _hasValue: bool,
        }
        methods {
            static fn Create(labelIndex: i32, hasValue: bool) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LeaveExceptionHandlerInstruction>;
            ctor fn New(labelIndex: i32, hasValue: bool);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(labelIndex: i32, hasValue: bool) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
