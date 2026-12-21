use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+LikeNode")]
cordl_type! {
    #[il2cpp("System.Data", "LikeNode", feature = "System+Data+LikeNode")]
    class LikeNode: crate::System::Data::BinaryNode {
        fields {
            pub _kind: i32,
            pub _pattern: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AnalyzePattern(pat: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn Eval(row: __il::Gc<crate::System::Data::DataRow>, version: crate::System::Data::DataRowVersion) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(table: __il::Gc<crate::System::Data::DataTable>, op: i32, left: __il::Gc<crate::System::Data::ExpressionNode>, right: __il::Gc<crate::System::Data::ExpressionNode>);
            inst fn _ctor(table: __il::Gc<crate::System::Data::DataTable>, op: i32, left: __il::Gc<crate::System::Data::ExpressionNode>, right: __il::Gc<crate::System::Data::ExpressionNode>) = ".ctor";
        }
    }
}
