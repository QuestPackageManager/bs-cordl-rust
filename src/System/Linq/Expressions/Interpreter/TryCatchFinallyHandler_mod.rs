use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+TryCatchFinallyHandler")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "TryCatchFinallyHandler", feature = "System+Linq+Expressions+Interpreter+TryCatchFinallyHandler")]
    class TryCatchFinallyHandler: __il::Il2CppObject {
        fields {
            pub TryStartIndex: i32,
            pub TryEndIndex: i32,
            pub FinallyStartIndex: i32,
            pub FinallyEndIndex: i32,
            pub GotoEndTargetIndex: i32,
            pub _handlers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>,
        }
        methods {
            static fn FilterPasses(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, exception: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, filter: __il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionFilter>) -> bool;
            inst fn HasHandler(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, exception: __il::Gc<crate::System::Exception>, handler: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>, unwrappedException: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> bool;
            ctor fn New_Il2CppArray0(tryStart: i32, tryEnd: i32, gotoEndTargetIndex: i32, handlers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>);
            ctor fn New_i32_i32_Il2CppArray1(tryStart: i32, tryEnd: i32, gotoEndLabelIndex: i32, finallyStart: i32, finallyEnd: i32, handlers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>);
            inst fn _ctor_Il2CppArray0(tryStart: i32, tryEnd: i32, gotoEndTargetIndex: i32, handlers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>) = ".ctor";
            inst fn _ctor_i32_i32_Il2CppArray1(tryStart: i32, tryEnd: i32, gotoEndLabelIndex: i32, finallyStart: i32, finallyEnd: i32, handlers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>) = ".ctor";
            inst fn get_Handlers() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::ExceptionHandler>>>;
            inst fn get_IsCatchBlockExist() -> bool;
            inst fn get_IsFinallyBlockExist() -> bool;
        }
    }
}
