use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableValue"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InitializeLocalInstruction/ImmutableValue", feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableValue")]
    class InitializeLocalInstruction_ImmutableValue: crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
        implements {
            crate::System::Linq::Expressions::Interpreter::IBoxableInstruction,
        }
        fields {
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn BoxIfIndexMatches(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New(index: i32, defaultValue: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(index: i32, defaultValue: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
