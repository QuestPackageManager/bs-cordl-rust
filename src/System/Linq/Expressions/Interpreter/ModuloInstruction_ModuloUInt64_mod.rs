use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloUInt64")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ModuloInstruction/ModuloUInt64", feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloUInt64")]
    class ModuloInstruction_ModuloUInt64: crate::System::Linq::Expressions::Interpreter::ModuloInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
