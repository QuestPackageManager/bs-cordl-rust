use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ModuloInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ModuloInstruction", feature = "System+Linq+Expressions+Interpreter+ModuloInstruction")]
    class ModuloInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = ModuloInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloDouble")]
            pub ModuloDouble = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloInt16")]
            pub ModuloInt16 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloInt32")]
            pub ModuloInt32 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloInt64")]
            pub ModuloInt64 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloSingle")]
            pub ModuloSingle = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloUInt16")]
            pub ModuloUInt16 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloUInt32")]
            pub ModuloUInt32 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloUInt64")]
            pub ModuloUInt64 = crate::System::Linq::Expressions::Interpreter::ModuloInstruction_ModuloUInt64;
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
