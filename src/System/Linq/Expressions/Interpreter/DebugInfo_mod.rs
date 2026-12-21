use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DebugInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DebugInfo", feature = "System+Linq+Expressions+Interpreter+DebugInfo")]
    class DebugInfo: __il::Il2CppObject {
        fields {
            pub StartLine: i32,
            pub EndLine: i32,
            pub Index: i32,
            pub FileName: __il::Gc<__il::Il2CppString>,
            pub IsClear: bool,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DebugInfo+DebugInfoComparer")]
            pub DebugInfoComparer = crate::System::Linq::Expressions::Interpreter::DebugInfo_DebugInfoComparer;
        }
        methods {
            static fn GetMatchingDebugInfo(debugInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>>, index: i32) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>;
            ctor fn New();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DebugInfo+DebugInfoComparer")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DebugInfo/DebugInfoComparer", feature = "System+Linq+Expressions+Interpreter+DebugInfo+DebugInfoComparer")]
    class DebugInfo_DebugInfoComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_Generic_IComparer_System_Linq_Expressions_Interpreter_DebugInfo__Compare(d1: __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>, d2: __il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>) -> i32 = "System.Collections.Generic.IComparer<System.Linq.Expressions.Interpreter.DebugInfo>.Compare";
            inst fn _ctor() = ".ctor";
        }
    }
}
