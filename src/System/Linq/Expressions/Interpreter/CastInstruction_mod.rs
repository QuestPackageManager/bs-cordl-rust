use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+CastInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "CastInstruction", feature = "System+Linq+Expressions+Interpreter+CastInstruction")]
    class CastInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = CastInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionNoT")]
            pub CastInstructionNoT = crate::System::Linq::Expressions::Interpreter::CastInstruction_CastInstructionNoT;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+CastInstruction+CastInstructionT_1")]
            pub CastInstructionT_1<T> = crate::System::Linq::Expressions::Interpreter::CastInstruction_CastInstructionT_1<T>;
        }
        methods {
            static fn Create(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
