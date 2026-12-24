use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotEqualInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotEqualInstruction", feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction")]
    class NotEqualInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NotEqualInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualBoolean")]
            pub NotEqualBoolean = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualByte")]
            pub NotEqualByte = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualByteLiftedToNull")]
            pub NotEqualByteLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualByteLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualChar")]
            pub NotEqualChar = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualCharLiftedToNull")]
            pub NotEqualCharLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualCharLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualDouble")]
            pub NotEqualDouble = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualDoubleLiftedToNull")]
            pub NotEqualDoubleLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualDoubleLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt16")]
            pub NotEqualInt16 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt16LiftedToNull")]
            pub NotEqualInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt16LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32")]
            pub NotEqualInt32 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt32LiftedToNull")]
            pub NotEqualInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt32LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt64")]
            pub NotEqualInt64 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualInt64LiftedToNull")]
            pub NotEqualInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualInt64LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualReference")]
            pub NotEqualReference = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualReference;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByte")]
            pub NotEqualSByte = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSByteLiftedToNull")]
            pub NotEqualSByteLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSByteLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSingle")]
            pub NotEqualSingle = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualSingleLiftedToNull")]
            pub NotEqualSingleLiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualSingleLiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt16")]
            pub NotEqualUInt16 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt16LiftedToNull")]
            pub NotEqualUInt16LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt16LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt32")]
            pub NotEqualUInt32 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt32LiftedToNull")]
            pub NotEqualUInt32LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt32LiftedToNull;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt64")]
            pub NotEqualUInt64 = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotEqualInstruction+NotEqualUInt64LiftedToNull")]
            pub NotEqualUInt64LiftedToNull = crate::System::Linq::Expressions::Interpreter::NotEqualInstruction_NotEqualUInt64LiftedToNull;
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
