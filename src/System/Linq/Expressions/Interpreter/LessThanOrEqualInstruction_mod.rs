use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LessThanOrEqualInstruction", feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction")]
    class LessThanOrEqualInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = LessThanOrEqualInstruction_Methods {
        fields {
            pub _nullValue: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualByte")]
            pub LessThanOrEqualByte = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualChar")]
            pub LessThanOrEqualChar = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualDouble")]
            pub LessThanOrEqualDouble = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualInt16")]
            pub LessThanOrEqualInt16 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualInt32")]
            pub LessThanOrEqualInt32 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualInt64")]
            pub LessThanOrEqualInt64 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualSByte")]
            pub LessThanOrEqualSByte = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualSingle")]
            pub LessThanOrEqualSingle = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualUInt16")]
            pub LessThanOrEqualUInt16 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualUInt32")]
            pub LessThanOrEqualUInt32 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanOrEqualInstruction+LessThanOrEqualUInt64")]
            pub LessThanOrEqualUInt64 = crate::System::Linq::Expressions::Interpreter::LessThanOrEqualInstruction_LessThanOrEqualUInt64;
        }
        methods {
            static fn Create(_cordl_type: __il::Gc<crate::System::Type>, liftedToNull: bool) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New(nullValue: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(nullValue: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
