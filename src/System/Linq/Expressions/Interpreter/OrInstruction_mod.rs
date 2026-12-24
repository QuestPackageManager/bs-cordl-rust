use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+OrInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "OrInstruction", feature = "System+Linq+Expressions+Interpreter+OrInstruction")]
    class OrInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = OrInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrBoolean")]
            pub OrBoolean = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrByte")]
            pub OrByte = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrInt16")]
            pub OrInt16 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrInt32")]
            pub OrInt32 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrInt64")]
            pub OrInt64 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrSByte")]
            pub OrSByte = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrUInt16")]
            pub OrUInt16 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrUInt32")]
            pub OrUInt32 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+OrInstruction+OrUInt64")]
            pub OrUInt64 = crate::System::Linq::Expressions::Interpreter::OrInstruction_OrUInt64;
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
