use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NotInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NotInstruction", feature = "System+Linq+Expressions+Interpreter+NotInstruction")]
    class NotInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NotInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotBoolean")]
            pub NotBoolean = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotByte")]
            pub NotByte = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotInt16")]
            pub NotInt16 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotInt32")]
            pub NotInt32 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotInt64")]
            pub NotInt64 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotSByte")]
            pub NotSByte = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotUInt16")]
            pub NotUInt16 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotUInt32")]
            pub NotUInt32 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NotInstruction+NotUInt64")]
            pub NotUInt64 = crate::System::Linq::Expressions::Interpreter::NotInstruction_NotUInt64;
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
