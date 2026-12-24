use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ExclusiveOrInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ExclusiveOrInstruction", feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction")]
    class ExclusiveOrInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = ExclusiveOrInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrBoolean")]
            pub ExclusiveOrBoolean = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrByte")]
            pub ExclusiveOrByte = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrInt16")]
            pub ExclusiveOrInt16 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrInt32")]
            pub ExclusiveOrInt32 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrInt64")]
            pub ExclusiveOrInt64 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrSByte")]
            pub ExclusiveOrSByte = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrUInt16")]
            pub ExclusiveOrUInt16 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrUInt32")]
            pub ExclusiveOrUInt32 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ExclusiveOrInstruction+ExclusiveOrUInt64")]
            pub ExclusiveOrUInt64 = crate::System::Linq::Expressions::Interpreter::ExclusiveOrInstruction_ExclusiveOrUInt64;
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
