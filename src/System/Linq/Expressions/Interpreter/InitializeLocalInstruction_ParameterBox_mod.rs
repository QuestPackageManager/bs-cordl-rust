use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ParameterBox"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InitializeLocalInstruction/ParameterBox", feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ParameterBox")]
    class InitializeLocalInstruction_ParameterBox: crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
        methods {
            ctor fn New(index: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(index: i32) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
