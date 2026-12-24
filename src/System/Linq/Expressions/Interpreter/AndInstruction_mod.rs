use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AndInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AndInstruction", feature = "System+Linq+Expressions+Interpreter+AndInstruction")]
    class AndInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = AndInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndBoolean")]
            pub AndBoolean = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndBoolean;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndByte")]
            pub AndByte = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndInt16")]
            pub AndInt16 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndInt32")]
            pub AndInt32 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndInt64")]
            pub AndInt64 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndSByte")]
            pub AndSByte = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndSByte;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndUInt16")]
            pub AndUInt16 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndUInt32")]
            pub AndUInt32 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AndInstruction+AndUInt64")]
            pub AndUInt64 = crate::System::Linq::Expressions::Interpreter::AndInstruction_AndUInt64;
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
