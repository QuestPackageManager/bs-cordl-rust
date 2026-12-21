use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NullableMethodCallInstruction/GetValueOrDefault", feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault")]
    class NullableMethodCallInstruction_GetValueOrDefault: crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction {
        fields {
            pub _defaultValueType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(mi: __il::Gc<crate::System::Reflection::MethodInfo>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(mi: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
        }
    }
}
