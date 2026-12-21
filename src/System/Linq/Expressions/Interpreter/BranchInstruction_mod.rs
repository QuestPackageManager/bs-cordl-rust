use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+BranchInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "BranchInstruction", feature = "System+Linq+Expressions+Interpreter+BranchInstruction")]
    class BranchInstruction: crate::System::Linq::Expressions::Interpreter::OffsetInstruction, fields_at = 0x14 {
        fields {
            pub _hasResult: bool,
            pub _hasValue: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New__cordl_bool__cordl_bool1(hasResult: bool, hasValue: bool);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor__cordl_bool__cordl_bool1(hasResult: bool, hasValue: bool) = ".ctor";
            virtual(11) fn get_Cache() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>>>;
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
