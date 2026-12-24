use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+GreaterThanInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "GreaterThanInstruction", feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction")]
    class GreaterThanInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = GreaterThanInstruction_Methods {
        fields {
            pub _nullValue: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanByte")]
            pub GreaterThanByte = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanChar")]
            pub GreaterThanChar = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanDouble")]
            pub GreaterThanDouble = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanInt16")]
            pub GreaterThanInt16 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanInt32")]
            pub GreaterThanInt32 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanInt64")]
            pub GreaterThanInt64 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanSByte")]
            pub GreaterThanSByte = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanSingle")]
            pub GreaterThanSingle = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanUInt16")]
            pub GreaterThanUInt16 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanUInt32")]
            pub GreaterThanUInt32 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+GreaterThanInstruction+GreaterThanUInt64")]
            pub GreaterThanUInt64 = crate::System::Linq::Expressions::Interpreter::GreaterThanInstruction_GreaterThanUInt64;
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
