use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LessThanInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LessThanInstruction", feature = "System+Linq+Expressions+Interpreter+LessThanInstruction")]
    class LessThanInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = LessThanInstruction_Methods {
        fields {
            pub _nullValue: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanByte")]
            pub LessThanByte = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanChar")]
            pub LessThanChar = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanChar;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanDouble")]
            pub LessThanDouble = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanInt16")]
            pub LessThanInt16 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanInt32")]
            pub LessThanInt32 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanInt64")]
            pub LessThanInt64 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanSByte")]
            pub LessThanSByte = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanSingle")]
            pub LessThanSingle = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanUInt16")]
            pub LessThanUInt16 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanUInt32")]
            pub LessThanUInt32 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanUInt64")]
            pub LessThanUInt64 = crate::System::Linq::Expressions::Interpreter::LessThanInstruction_LessThanUInt64;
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
