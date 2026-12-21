use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ExceptionHandler")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ExceptionHandler", feature = "System+Linq+Expressions+Interpreter+ExceptionHandler")]
    class ExceptionHandler: __il::Il2CppObject {
        fields {
            pub _exceptionType: __il::Gc<crate::System::Type>,
            pub LabelIndex: i32,
            pub HandlerStartIndex: i32,
            pub HandlerEndIndex: i32,
            pub Filter: __il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionFilter>,
        }
        methods {
            inst fn Matches(exceptionType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New(labelIndex: i32, handlerStartIndex: i32, handlerEndIndex: i32, exceptionType: __il::Gc<crate::System::Type>, filter: __il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionFilter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(labelIndex: i32, handlerStartIndex: i32, handlerEndIndex: i32, exceptionType: __il::Gc<crate::System::Type>, filter: __il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionFilter>) = ".ctor";
        }
    }
}
