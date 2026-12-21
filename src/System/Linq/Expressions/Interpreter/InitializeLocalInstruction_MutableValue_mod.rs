use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableValue"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InitializeLocalInstruction/MutableValue", feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableValue")]
    class InitializeLocalInstruction_MutableValue: crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
        implements {
            crate::System::Linq::Expressions::Interpreter::IBoxableInstruction,
        }
        fields {
            pub _type: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn BoxIfIndexMatches(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New(index: i32, _cordl_type: __il::Gc<crate::System::Type>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(index: i32, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
