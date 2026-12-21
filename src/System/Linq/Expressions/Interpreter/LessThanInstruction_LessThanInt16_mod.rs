use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanInt16"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LessThanInstruction/LessThanInt16", feature = "System+Linq+Expressions+Interpreter+LessThanInstruction+LessThanInt16")]
    class LessThanInstruction_LessThanInt16: crate::System::Linq::Expressions::Interpreter::LessThanInstruction {
        methods {
            ctor fn New(nullValue: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(nullValue: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
