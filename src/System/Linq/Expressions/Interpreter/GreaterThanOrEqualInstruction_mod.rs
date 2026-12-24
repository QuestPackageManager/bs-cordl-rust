use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "GreaterThanOrEqualInstruction", feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction")]
    class GreaterThanOrEqualInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = GreaterThanOrEqualInstruction_Methods {
        fields {
            pub _nullValue: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualByte")]
            pub GreaterThanOrEqualByte = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualChar")]
            pub GreaterThanOrEqualChar = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualDouble")]
            pub GreaterThanOrEqualDouble = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualInt16")]
            pub GreaterThanOrEqualInt16 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualInt32")]
            pub GreaterThanOrEqualInt32 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualInt64")]
            pub GreaterThanOrEqualInt64 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualSByte")]
            pub GreaterThanOrEqualSByte = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualSingle")]
            pub GreaterThanOrEqualSingle = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualUInt16")]
            pub GreaterThanOrEqualUInt16 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualUInt32")]
            pub GreaterThanOrEqualUInt32 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanOrEqualInstruction+GreaterThanOrEqualUInt64")]
            pub GreaterThanOrEqualUInt64 = crate::System::Linq::Expressions::Interpreter::GreaterThanOrEqualInstruction_GreaterThanOrEqualUInt64;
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
