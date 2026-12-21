use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InterpretedFrameInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InterpretedFrameInfo", feature = "System+Linq+Expressions+Interpreter+InterpretedFrameInfo")]
    struct InterpretedFrameInfo {
        fields {
            pub _methodName: __il::Gc<__il::Il2CppString>,
            pub _debugInfo: __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(methodName: __il::Gc<__il::Il2CppString>, info: __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>) = ".ctor";
        }
    }
}
