use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NewArrayInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NewArrayInstruction", feature = "System+Linq+Expressions+Interpreter+NewArrayInstruction")]
    class NewArrayInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _elementType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(elementType: __il::Gc<crate::System::Type>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(elementType: __il::Gc<crate::System::Type>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
