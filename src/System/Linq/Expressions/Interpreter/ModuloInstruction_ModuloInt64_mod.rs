use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloInt64")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ModuloInstruction/ModuloInt64", feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloInt64")]
    class ModuloInstruction_ModuloInt64: crate::System::Linq::Expressions::Interpreter::ModuloInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
