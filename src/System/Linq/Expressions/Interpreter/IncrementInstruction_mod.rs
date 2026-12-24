use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+IncrementInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IncrementInstruction", feature = "System+Linq+Expressions+Interpreter+IncrementInstruction")]
    class IncrementInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = IncrementInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementDouble")]
            pub IncrementDouble = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementInt16")]
            pub IncrementInt16 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementInt32")]
            pub IncrementInt32 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementInt64")]
            pub IncrementInt64 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementSingle")]
            pub IncrementSingle = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementUInt16")]
            pub IncrementUInt16 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementUInt32")]
            pub IncrementUInt32 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+IncrementInstruction+IncrementUInt64")]
            pub IncrementUInt64 = crate::System::Linq::Expressions::Interpreter::IncrementInstruction_IncrementUInt64;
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
