use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulInstruction", feature = "System+Linq+Expressions+Interpreter+MulInstruction")]
    class MulInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = MulInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulDouble")]
            pub MulDouble = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulInt16")]
            pub MulInt16 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulInt32")]
            pub MulInt32 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulInt64")]
            pub MulInt64 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulSingle")]
            pub MulSingle = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulUInt16")]
            pub MulUInt16 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulUInt32")]
            pub MulUInt32 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulInstruction+MulUInt64")]
            pub MulUInt64 = crate::System::Linq::Expressions::Interpreter::MulInstruction_MulUInt64;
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
