use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EnterTryFaultInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EnterTryFaultInstruction", feature = "System+Linq+Expressions+Interpreter+EnterTryFaultInstruction")]
    class EnterTryFaultInstruction: crate::System::Linq::Expressions::Interpreter::IndexedBranchInstruction {
        fields {
            pub _tryHandler: __il::Gc<crate::System::Linq::Expressions::Interpreter::TryFaultHandler>,
        }
        methods {
            ctor fn New(targetIndex: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn SetTryHandler(tryHandler: __il::Gc<crate::System::Linq::Expressions::Interpreter::TryFaultHandler>);
            inst fn _ctor(targetIndex: i32) = ".ctor";
            inst fn get_Handler() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::TryFaultHandler>;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_ProducedContinuations() -> i32;
        }
    }
}
