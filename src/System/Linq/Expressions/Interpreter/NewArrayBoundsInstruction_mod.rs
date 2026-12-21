use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NewArrayBoundsInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NewArrayBoundsInstruction", feature = "System+Linq+Expressions+Interpreter+NewArrayBoundsInstruction")]
    class NewArrayBoundsInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _elementType: __il::Gc<crate::System::Type>,
            pub _rank: i32,
        }
        methods {
            ctor fn New(elementType: __il::Gc<crate::System::Type>, rank: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(elementType: __il::Gc<crate::System::Type>, rank: i32) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
