use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+NamespaceListNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "NamespaceListNode", feature = "System+Xml+Schema+NamespaceListNode")]
    class NamespaceListNode: crate::System::Xml::Schema::SyntaxTreeNode {
        fields {
            pub namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>,
            pub particle: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            virtual(8) fn GetResolvedSymbols(symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>) -> __il::Gc<crate::System::Collections::ICollection>;
            ctor fn New(namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>, particle: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(namespaceList: __il::Gc<crate::System::Xml::Schema::NamespaceList>, particle: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(6) fn get_IsNullable() -> bool;
        }
    }
}
