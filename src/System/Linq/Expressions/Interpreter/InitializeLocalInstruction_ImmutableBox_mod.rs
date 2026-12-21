use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableBox"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InitializeLocalInstruction/ImmutableBox", feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableBox")]
    class InitializeLocalInstruction_ImmutableBox: crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction {
        fields {
            pub _defaultValue: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(index: i32, defaultValue: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(index: i32, defaultValue: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
