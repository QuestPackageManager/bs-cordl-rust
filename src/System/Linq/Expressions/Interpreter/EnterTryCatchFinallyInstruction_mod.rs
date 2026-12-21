use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EnterTryCatchFinallyInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EnterTryCatchFinallyInstruction", feature = "System+Linq+Expressions+Interpreter+EnterTryCatchFinallyInstruction")]
    class EnterTryCatchFinallyInstruction: crate::System::Linq::Expressions::Interpreter::IndexedBranchInstruction, fields_at = 0x14 {
        fields {
            pub _hasFinally: bool,
            pub _tryHandler: __il::Gc<crate::System::Linq::Expressions::Interpreter::TryCatchFinallyHandler>,
        }
        methods {
            static fn CreateTryCatch() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::EnterTryCatchFinallyInstruction>;
            static fn CreateTryFinally(labelIndex: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::EnterTryCatchFinallyInstruction>;
            ctor fn New(targetIndex: i32, hasFinally: bool);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn SetTryHandler(tryHandler: __il::Gc<crate::System::Linq::Expressions::Interpreter::TryCatchFinallyHandler>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(targetIndex: i32, hasFinally: bool) = ".ctor";
            inst fn get_Handler() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::TryCatchFinallyHandler>;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_ProducedContinuations() -> i32;
        }
    }
}
