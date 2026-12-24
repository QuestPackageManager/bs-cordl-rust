use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+MulOvfInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "MulOvfInstruction", feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction")]
    class MulOvfInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = MulOvfInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfInt16")]
            pub MulOvfInt16 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfInt32")]
            pub MulOvfInt32 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfInt64")]
            pub MulOvfInt64 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfUInt16")]
            pub MulOvfUInt16 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfUInt32")]
            pub MulOvfUInt32 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+MulOvfInstruction+MulOvfUInt64")]
            pub MulOvfUInt64 = crate::System::Linq::Expressions::Interpreter::MulOvfInstruction_MulOvfUInt64;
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
