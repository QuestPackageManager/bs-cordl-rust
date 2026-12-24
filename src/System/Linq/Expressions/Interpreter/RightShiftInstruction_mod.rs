use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+RightShiftInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "RightShiftInstruction", feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction")]
    class RightShiftInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = RightShiftInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftByte")]
            pub RightShiftByte = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftInt16")]
            pub RightShiftInt16 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftInt32")]
            pub RightShiftInt32 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftInt64")]
            pub RightShiftInt64 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftSByte")]
            pub RightShiftSByte = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftUInt16")]
            pub RightShiftUInt16 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftUInt32")]
            pub RightShiftUInt32 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+RightShiftInstruction+RightShiftUInt64")]
            pub RightShiftUInt64 = crate::System::Linq::Expressions::Interpreter::RightShiftInstruction_RightShiftUInt64;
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
