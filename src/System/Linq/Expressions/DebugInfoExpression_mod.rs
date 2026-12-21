use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+DebugInfoExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "DebugInfoExpression", feature = "System+Linq+Expressions+DebugInfoExpression")]
    class DebugInfoExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Document_k__BackingField: __il::Gc<crate::System::Linq::Expressions::SymbolDocumentInfo>,
        }
        methods {
            inst fn get_Document() -> __il::Gc<crate::System::Linq::Expressions::SymbolDocumentInfo>;
            virtual(11) fn get_EndLine() -> i32;
            virtual(12) fn get_IsClear() -> bool;
            virtual(10) fn get_StartLine() -> i32;
        }
    }
}
