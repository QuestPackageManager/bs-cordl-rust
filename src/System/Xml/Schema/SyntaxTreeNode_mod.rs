use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+SyntaxTreeNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "SyntaxTreeNode", feature = "System+Xml+Schema+SyntaxTreeNode")]
    class SyntaxTreeNode: __il::Il2CppObject, contract = SyntaxTreeNode_Methods {
        methods {
            abstract(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            abstract(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(6) fn get_IsNullable() -> bool;
            virtual(7) fn get_IsRangeNode() -> bool;
        }
    }
}
