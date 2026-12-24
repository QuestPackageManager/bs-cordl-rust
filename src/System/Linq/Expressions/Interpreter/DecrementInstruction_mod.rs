use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DecrementInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DecrementInstruction", feature = "System+Linq+Expressions+Interpreter+DecrementInstruction")]
    class DecrementInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = DecrementInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementDouble")]
            pub DecrementDouble = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementInt16")]
            pub DecrementInt16 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementInt32")]
            pub DecrementInt32 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementInt64")]
            pub DecrementInt64 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementSingle")]
            pub DecrementSingle = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementUInt16")]
            pub DecrementUInt16 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementUInt32")]
            pub DecrementUInt32 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DecrementInstruction+DecrementUInt64")]
            pub DecrementUInt64 = crate::System::Linq::Expressions::Interpreter::DecrementInstruction_DecrementUInt64;
        }
        methods {
            static fn Create(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
