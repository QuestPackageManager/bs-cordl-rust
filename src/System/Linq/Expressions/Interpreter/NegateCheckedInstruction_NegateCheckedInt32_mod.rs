use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NegateCheckedInstruction+NegateCheckedInt32"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NegateCheckedInstruction/NegateCheckedInt32", feature = "System+Linq+Expressions+Interpreter+NegateCheckedInstruction+NegateCheckedInt32")]
    class NegateCheckedInstruction_NegateCheckedInt32: crate::System::Linq::Expressions::Interpreter::NegateCheckedInstruction {
        methods {
            ctor fn New();
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor() = ".ctor";
        }
    }
}
