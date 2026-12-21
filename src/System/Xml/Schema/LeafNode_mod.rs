use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+LeafNode")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "LeafNode", feature = "System+Xml+Schema+LeafNode")]
    class LeafNode: crate::System::Xml::Schema::SyntaxTreeNode {
        fields {
            pub pos: i32,
        }
        methods {
            virtual(5) fn ConstructPos(firstpos: __il::Gc<crate::System::Xml::Schema::BitSet>, lastpos: __il::Gc<crate::System::Xml::Schema::BitSet>, followpos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::Schema::BitSet>>>);
            virtual(4) fn ExpandTree(parent: __il::Gc<crate::System::Xml::Schema::InteriorNode>, symbols: __il::Gc<crate::System::Xml::Schema::SymbolsDictionary>, positions: __il::Gc<crate::System::Xml::Schema::Positions>);
            ctor fn New(pos: i32);
            inst fn _ctor(pos: i32) = ".ctor";
            virtual(6) fn get_IsNullable() -> bool;
            inst fn get_Pos() -> i32;
            inst fn set_Pos(value: i32);
        }
    }
}
