use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+GotoInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "GotoInstruction", feature = "System+Linq+Expressions+Interpreter+GotoInstruction")]
    class GotoInstruction: crate::System::Linq::Expressions::Interpreter::IndexedBranchInstruction, fields_at = 0x14 {
        fields {
            pub _hasResult: bool,
            pub _hasValue: bool,
            pub _labelTargetGetsValue: bool,
        }
        methods {
            static fn Create(labelIndex: i32, hasResult: bool, hasValue: bool, labelTargetGetsValue: bool) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::GotoInstruction>;
            ctor fn New(targetIndex: i32, hasResult: bool, hasValue: bool, labelTargetGetsValue: bool);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(targetIndex: i32, hasResult: bool, hasValue: bool, labelTargetGetsValue: bool) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
