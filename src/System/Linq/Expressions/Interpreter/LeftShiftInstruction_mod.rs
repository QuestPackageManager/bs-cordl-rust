use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LeftShiftInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LeftShiftInstruction", feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction")]
    class LeftShiftInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = LeftShiftInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftByte")]
            pub LeftShiftByte = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftInt16")]
            pub LeftShiftInt16 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftInt32")]
            pub LeftShiftInt32 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftInt64")]
            pub LeftShiftInt64 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftSByte")]
            pub LeftShiftSByte = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftUInt16")]
            pub LeftShiftUInt16 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftUInt32")]
            pub LeftShiftUInt32 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LeftShiftInstruction+LeftShiftUInt64")]
            pub LeftShiftUInt64 = crate::System::Linq::Expressions::Interpreter::LeftShiftInstruction_LeftShiftUInt64;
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
