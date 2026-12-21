use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+CreateDelegateInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CreateDelegateInstruction", feature = "System+Linq+Expressions+Interpreter+CreateDelegateInstruction")]
    class CreateDelegateInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _creator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>,
        }
        methods {
            ctor fn New(delegateCreator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(delegateCreator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
