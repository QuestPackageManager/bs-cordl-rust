use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+EqualInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "EqualInstruction", feature = "System+Linq+Expressions+Interpreter+EqualInstruction")]
    class EqualInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = EqualInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualBoolean")]
            pub EqualBoolean = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualBooleanLiftedToNull")]
            pub EqualBooleanLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualBooleanLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualByte")]
            pub EqualByte = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualByteLiftedToNull")]
            pub EqualByteLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualByteLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualChar")]
            pub EqualChar = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualCharLiftedToNull")]
            pub EqualCharLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualCharLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualDouble")]
            pub EqualDouble = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualDoubleLiftedToNull")]
            pub EqualDoubleLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualDoubleLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt16")]
            pub EqualInt16 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt16LiftedToNull")]
            pub EqualInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt16LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt32")]
            pub EqualInt32 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt32LiftedToNull")]
            pub EqualInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt32LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt64")]
            pub EqualInt64 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualInt64LiftedToNull")]
            pub EqualInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualInt64LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualReference")]
            pub EqualReference = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualReference;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSByte")]
            pub EqualSByte = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSByteLiftedToNull")]
            pub EqualSByteLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSByteLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSingle")]
            pub EqualSingle = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualSingleLiftedToNull")]
            pub EqualSingleLiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualSingleLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt16")]
            pub EqualUInt16 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt16LiftedToNull")]
            pub EqualUInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt16LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt32")]
            pub EqualUInt32 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt32LiftedToNull")]
            pub EqualUInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt32LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt64")]
            pub EqualUInt64 = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+EqualInstruction+EqualUInt64LiftedToNull")]
            pub EqualUInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::EqualInstruction_EqualUInt64LiftedToNull;
        }
        methods {
            static fn Create(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
