use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloDouble")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ModuloInstruction/ModuloDouble", feature = "System+Linq+Expressions+Interpreter+ModuloInstruction+ModuloDouble")]
    class ModuloInstruction_ModuloDouble: crate::System::Linq::Expressions::Interpreter::ModuloInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
